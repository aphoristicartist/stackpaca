//! A change plan is a short-lived snapshot. The caller approves its digest
//! separately. Never accept a provider command, resource ID or journal path
//! supplied as an execution instruction by the model.
use crate::{runner, tools::Ctx};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::PathBuf, time::Duration};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

pub const MANAGED: [&str; 2] = ["cloudflare-d1", "neon"];

pub fn available(ctx: &Ctx, id: &str) -> bool {
    MANAGED.contains(&id)
        && ctx.catalog.find(id).is_some_and(|p| {
            !ctx.catalog.overrides.contains(&p.id)
                && !ctx.catalog.overrides.contains(ctx.catalog.account_id(p))
        })
}
fn now() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}
fn digest(v: &Value) -> String {
    format!("{:x}", Sha256::digest(v.to_string()))
}
fn valid_id(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit())
}
fn slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 63
        && !s.starts_with('-')
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Target {
    provider: String,
    name: String,
    scope: String,
    #[serde(default)]
    parent_branch: Option<String>,
    #[serde(default)]
    ttl_hours: Option<u32>,
    #[serde(default)]
    jurisdiction: Option<String>,
}
impl Target {
    fn neon(&self) -> bool {
        self.provider == "neon"
    }
    fn validate_scope(&self, ctx: &Ctx) -> Result<(), String> {
        if !MANAGED.contains(&self.provider.as_str()) || !slug(&self.scope) {
            return Err("Use cloudflare-d1 or neon, a short name and explicit scope".into());
        }
        if !available(ctx, &self.provider) {
            return Err("Managed operations require built-in adapters".into());
        }
        if !self.neon()
            && (self.scope.len() != 32 || !self.scope.bytes().all(|c| c.is_ascii_hexdigit()))
        {
            return Err("D1 requires a 32-hex Cloudflare account ID".into());
        }
        Ok(())
    }
    fn validate(&self, ctx: &Ctx) -> Result<(), String> {
        self.validate_scope(ctx)?;
        if !slug(&self.name) {
            return Err("Invalid resource name".into());
        }
        if self.neon() {
            if !self
                .parent_branch
                .as_deref()
                .is_some_and(|s| s.starts_with("br-") && slug(s))
                || !matches!(self.ttl_hours, Some(1..=72))
                || self.jurisdiction.is_some()
            {
                return Err("Neon requires a parent branch ID and 1–72 hour TTL, with no jurisdiction override".into());
            }
        } else if self.parent_branch.is_some()
            || self.ttl_hours.is_some()
            || !matches!(self.jurisdiction.as_deref(), None | Some("eu" | "us"))
        {
            return Err("D1 requires a 32-hex Cloudflare account ID and optionally eu or us jurisdiction. D1 has no automatic TTL.".into());
        }
        Ok(())
    }
    fn run(&self, ctx: &Ctx, mut args: Vec<String>) -> Result<runner::Captured, String> {
        self.validate_scope(ctx)?;
        let p = ctx.catalog.get(&self.provider)?;
        let mut vars = ctx.config.provider_env(&ctx.catalog, p);
        let bin = if self.neon() {
            args.extend([
                "--project-id".into(),
                self.scope.clone(),
                "--output".into(),
                "json".into(),
                "--no-color".into(),
            ]);
            "neon"
        } else {
            vars.push(("CLOUDFLARE_ACCOUNT_ID".into(), self.scope.clone()));
            "wrangler"
        };
        // Prevent project-local config, implicit bindings and writes to the user's worktree.
        let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
        Ok(runner::capture_in(
            bin,
            &args,
            &vars,
            Duration::from_secs(60),
            Some(temp.path()),
        ))
    }
    fn list(&self, ctx: &Ctx) -> Result<Vec<Resource>, String> {
        let args = if self.neon() {
            vec!["branches", "list"]
        } else {
            vec!["d1", "list", "--json"]
        };
        let out = self.run(ctx, args.into_iter().map(String::from).collect())?;
        if out.status != runner::RunStatus::Ok || out.truncated {
            return Err("Cannot establish complete scoped inventory. Check login, permissions and CLI version.".into());
        }
        let data: Vec<Value> =
            serde_json::from_str(&out.stdout).map_err(|_| "Expected a scoped JSON list")?;
        let mut rows = Vec::new();
        for v in data {
            let id = v
                .get("uuid")
                .or_else(|| v.get("id"))
                .and_then(Value::as_str)
                .filter(|s| slug(s))
                .ok_or("Inventory missing stable ID")?;
            let name = v["name"].as_str().ok_or("Inventory missing name")?;
            if v["project_id"].as_str().is_some_and(|s| s != self.scope)
                || v["account_id"].as_str().is_some_and(|s| s != self.scope)
            {
                return Err("Scope mismatch".into());
            }
            rows.push(Resource {
                id: id.into(),
                name: name.into(),
                protected: v["protected"] == true || v["default"] == true || v["primary"] == true,
                expires: v["expires_at"].as_str().map(String::from),
            });
        }
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(rows)
    }
    fn change(
        &self,
        ctx: &Ctx,
        delete_id: Option<&str>,
        expires: Option<&str>,
    ) -> Result<runner::Captured, String> {
        let mut args = match (self.neon(), delete_id) {
            (true, Some(id)) => vec!["branches", "delete", id],
            (true, None) => vec![
                "branches",
                "create",
                "--name",
                &self.name,
                "--parent",
                self.parent_branch.as_deref().ok_or("Missing parent")?,
                "--schema-only",
                "--no-secrets",
                "--expires-at",
                expires.ok_or("Missing expiration")?,
            ],
            (false, Some(_)) => vec!["d1", "delete", &self.name, "--skip-confirmation"],
            (false, None) => vec!["d1", "create", &self.name],
        };
        if delete_id.is_none()
            && let Some(j) = self.jurisdiction.as_deref()
        {
            args.extend(["--jurisdiction", j]);
        }
        self.run(ctx, args.into_iter().map(String::from).collect())
    }
}

pub fn scoped_count(ctx: &Ctx, provider: &str, scope: &str) -> Result<usize, String> {
    let target = Target {
        provider: provider.into(),
        scope: scope.into(),
        name: String::new(),
        parent_branch: None,
        ttl_hours: None,
        jurisdiction: None,
    };
    Ok(target.list(ctx)?.len())
}

#[derive(Serialize)]
struct Resource {
    id: String,
    name: String,
    protected: bool,
    expires: Option<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    operation_id: String,
    target: Target,
    resource_id: Option<String>,
    status: String,
    created_at: i64,
    expires_at: Option<String>,
    last_plan: String,
}
fn directory(ctx: &Ctx) -> Result<PathBuf, String> {
    Ok(ctx
        .config_path
        .parent()
        .ok_or("No configuration directory")?
        .join("operations"))
}
fn file(ctx: &Ctx, id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err("Invalid operation ID".into());
    }
    Ok(directory(ctx)?.join(format!("{id}.json")))
}
fn read(ctx: &Ctx, id: &str) -> Result<Receipt, String> {
    let data = fs::read(file(ctx, id)?).map_err(|_| "Cannot read operation receipt")?;
    let r: Receipt = serde_json::from_slice(&data).map_err(|_| "Invalid operation receipt")?;
    r.target.validate(ctx)?;
    if r.operation_id != id || r.resource_id.as_deref().is_some_and(|s| !slug(s)) {
        return Err("Invalid receipt identity".into());
    }
    Ok(r)
}
fn save(ctx: &Ctx, r: &Receipt) -> Result<(), String> {
    let mut temp = tempfile::NamedTempFile::new_in(directory(ctx)?).map_err(|e| e.to_string())?;
    serde_json::to_writer(&mut temp, r).map_err(|e| e.to_string())?;
    temp.flush()
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    temp.persist(file(ctx, &r.operation_id)?)
        .map_err(|e| e.to_string())?;
    #[cfg(unix)]
    fs::File::open(directory(ctx)?)
        .and_then(|d| d.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(())
}
fn records(ctx: &Ctx) -> Result<Vec<Receipt>, String> {
    let dir = directory(ctx)?;
    if !dir.try_exists().map_err(|e| e.to_string())? {
        return Ok(Vec::new());
    }
    let mut rows = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|s| s == "json") {
            rows.push(read(
                ctx,
                path.file_stem()
                    .and_then(|x| x.to_str())
                    .ok_or("Invalid receipt name")?,
            )?);
        }
    }
    rows.sort_by_key(|r| std::cmp::Reverse(r.created_at));
    Ok(rows)
}
pub fn operations(ctx: &Ctx, id: Option<&str>, due: bool) -> Result<Value, String> {
    if let Some(id) = id {
        return Ok(json!(read(ctx, id)?));
    }
    let mut rows = records(ctx)?;
    if due {
        rows.retain(|r| {
            r.status != "deleted"
                && (r.status != "created"
                    || r.expires_at
                        .as_deref()
                        .and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok())
                        .is_some_and(|t| t.unix_timestamp() <= now()))
        })
    }
    Ok(json!({"schema_version":1,"operations":rows,"read_only":true}))
}
pub fn verify(ctx: &Ctx, id: &str) -> Result<Value, String> {
    let r = read(ctx, id)?;
    let rows = r.target.list(ctx)?;
    let found = rows
        .iter()
        .find(|item| Some(&item.id) == r.resource_id.as_ref());
    let expiry_matches = |item: &Resource| {
        r.expires_at.as_deref().is_none_or(|expected| {
            item.expires
                .as_deref()
                .and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok())
                .is_some_and(|t| {
                    OffsetDateTime::parse(expected, &Rfc3339)
                        .is_ok_and(|e| e.unix_timestamp() == t.unix_timestamp())
                })
        })
    };
    let state = match found {
        Some(item)
            if item.name != r.target.name || r.status == "deleted" || !expiry_matches(item) =>
        {
            "conflict"
        }
        Some(_) => "present",
        None if rows.iter().any(|item| item.name == r.target.name) => "conflict",
        None if r.resource_id.is_none() => "unknown",
        None => "absent",
    };
    let expired = r
        .expires_at
        .as_deref()
        .and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok())
        .is_some_and(|t| t.unix_timestamp() <= now());
    let expected = if r.status == "deleted" || expired {
        "absent"
    } else {
        "present"
    };
    let verified = r.status != "unknown" && state == expected;
    // Only expose a binding for a positively identified and still-owned resource.
    let binding = if verified && state == "present" {
        Some(if r.target.neon() {
            json!({"project_id":r.target.scope,"branch_id":r.resource_id})
        } else {
            json!({"d1_databases":[{"binding":"DB","database_name":r.target.name,"database_id":r.resource_id}]})
        })
    } else {
        None
    };
    Ok(
        json!({"schema_version":1,"operation_id":id,"recorded":r.status,"status":state,"resource":found,
         "expected":expected,"verified":verified,"binding":binding,
         "verified_at":now(),"scope":r.target.scope,"note":"Identity check only. Billing and application health require separate verification."}),
    )
}

// A deletion can only come from a verified, locally created receipt.
fn prepare(
    ctx: &Ctx,
    target: Target,
    operation: Option<&str>,
    issued: i64,
) -> Result<Value, String> {
    target.validate(ctx)?;
    let rows = target.list(ctx)?;
    let matched = rows.iter().find(|r| r.name == target.name);
    let mut delete_id = None;
    let mut expiration = None;
    if let Some(operation) = operation {
        let receipt = read(ctx, operation)?;
        if receipt.status != "created" || receipt.target != target {
            return Err("No verified creation receipt for this target".into());
        }
        let owned = matched.ok_or("Recorded resource no longer present")?;
        if owned.protected
            || Some(&owned.id) != receipt.resource_id.as_ref()
            || rows.iter().filter(|r| r.name == target.name).count() != 1
        {
            return Err("Resource is protected, ambiguous or identity changed".into());
        }
        delete_id = Some(owned.id.clone());
    } else {
        if matched.is_some() {
            return Err("Name already in use. Inspect for reuse. No resource adopted.".into());
        }
        if records(ctx)?.iter().any(|r| {
            r.target.provider == target.provider
                && r.target.scope == target.scope
                && r.target.name == target.name
                && r.status != "deleted"
        }) {
            return Err(
                "Existing operation for this target. Reconcile it before another create.".into(),
            );
        }
        let count_meter = if target.neon() {
            "branches"
        } else {
            "databases"
        };
        let limit = crate::planner::metering(ctx, &target.provider)
            .and_then(|l| l.meters.get(count_meter))
            .ok_or("Missing count limit")?;
        if rows.len() as u64 >= *limit {
            return Err("Free allocation may be exhausted. Inspect current plan.".into());
        }
        if target.neon() {
            if !rows
                .iter()
                .any(|r| Some(&r.id) == target.parent_branch.as_ref())
            {
                return Err("Parent branch absent from project inventory".into());
            }
            let seconds = issued + i64::from(target.ttl_hours.ok_or("Missing TTL")?) * 3600;
            expiration = Some(
                OffsetDateTime::from_unix_timestamp(seconds)
                    .map_err(|e| e.to_string())?
                    .format(&Rfc3339)
                    .map_err(|e| e.to_string())?,
            );
        }
    }
    let p = ctx.catalog.get(&target.provider)?;
    let mut plan = json!({"schema_version":1,"action":if delete_id.is_some(){"delete"}else{"create"},
        "target":target,"resource_id":delete_id,"operation_id":operation,"issued_at":issued,
        "review_until":issued+600,"expires_at":expiration,
        "inventory_digest":digest(&json!(rows)),"inventory_count":rows.len(),
        "pricing":p.pricing,"maximum_cost_usd":null,
        "cost":if operation.is_some(){"Deletion is irreversible. Existing charges and retained data may remain."}
           else{"Expected $0 only on an eligible Free plan within remaining allowances. Paid accounts may incur charges. No enforceable bound."},
        "effect":if operation.is_some(){"Delete the recorded resource and its data."}else if target.neon(){"Create an expiring schema-only branch with a read-write compute."}else{"Create an empty persistent D1 database. Separate cleanup is required."}});
    plan["digest"] = json!(digest(&plan));
    Ok(plan)
}
pub fn create_plan(ctx: &Ctx, v: &Value) -> Result<Value, String> {
    let target = serde_json::from_value(v.clone()).map_err(|e| format!("Invalid target: {e}"))?;
    prepare(ctx, target, None, now())
}
pub fn teardown(ctx: &Ctx, id: &str) -> Result<Value, String> {
    prepare(ctx, read(ctx, id)?.target, Some(id), now())
}

// Match the returned ID to a fresh scoped listing. A name alone is insufficient.
fn confirmed_id(text: &str, id: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .any(|part| part == id)
}

pub fn apply(ctx: &Ctx, plan: &Value, approved: &str) -> Result<Value, String> {
    if !valid_id(approved) || plan["digest"] != approved {
        return Err("Approval must match the reviewed plan digest".into());
    }
    let mut unsigned = plan.clone();
    unsigned
        .as_object_mut()
        .ok_or("Invalid plan")?
        .remove("digest");
    if digest(&unsigned) != approved {
        return Err("Plan was modified".into());
    }
    let dir = directory(ctx)?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(".lock"))
        .map_err(|e| e.to_string())?;
    lock.try_lock()
        .map_err(|_| "Another operation is in flight. Reconcile before retrying.".to_string())?;
    let operation = plan["operation_id"].as_str();
    let id = operation.unwrap_or(approved);
    if file(ctx, id)?.try_exists().map_err(|e| e.to_string())? {
        let existing = read(ctx, id)?;
        if existing.last_plan == approved || operation.is_none() {
            let mut value = json!(existing);
            value["replay"] = json!(true);
            return Ok(value);
        }
    }
    let issued = plan["issued_at"].as_i64().ok_or("Missing plan timestamp")?;
    if !issued
        .checked_add(600)
        .is_some_and(|end| (issued..=end).contains(&now()))
    {
        return Err("Expired or future plan. Prepare a fresh plan.".into());
    }
    let target: Target =
        serde_json::from_value(plan["target"].clone()).map_err(|_| "Invalid target")?;
    if prepare(ctx, target.clone(), operation, issued)? != *plan || now() - issued > 600 {
        return Err("Plan or inventory changed. Review a new plan.".into());
    }
    let mut receipt = if let Some(op) = operation {
        read(ctx, op)?
    } else {
        Receipt {
            operation_id: id.into(),
            target: target.clone(),
            status: String::new(),
            resource_id: None,
            created_at: now(),
            expires_at: plan["expires_at"].as_str().map(String::from),
            last_plan: String::new(),
        }
    };
    receipt.status = "unknown".into();
    receipt.last_plan = approved.into();
    save(ctx, &receipt)?;
    eprintln!(
        "{} {} in {} [{}]. {} Operation {}",
        plan["action"], target.name, target.scope, target.provider, plan["cost"], id
    );
    let out = target.change(
        ctx,
        plan["resource_id"].as_str(),
        receipt.expires_at.as_deref(),
    )?;
    if out.status == runner::RunStatus::Ok
        && !out.truncated
        && let Ok(rows) = target.list(ctx)
    {
        if operation.is_some() {
            if rows
                .iter()
                .all(|r| Some(&r.id) != receipt.resource_id.as_ref() && r.name != target.name)
            {
                receipt.status = "deleted".into();
            }
        } else if let Some(row) = rows.iter().find(|r| r.name == target.name)
            && rows.iter().filter(|r| r.name == target.name).count() == 1
            && confirmed_id(&out.stdout, &row.id)
            && !row.protected
        {
            receipt.resource_id = Some(row.id.clone());
            let expiry_ok = receipt.expires_at.as_deref().is_none_or(|expected| {
                row.expires
                    .as_deref()
                    .and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok())
                    .is_some_and(|t| {
                        OffsetDateTime::parse(expected, &Rfc3339)
                            .is_ok_and(|e| e.unix_timestamp() == t.unix_timestamp())
                    })
            });
            if expiry_ok {
                receipt.status = "created".into()
            }
        }
    }
    save(ctx, &receipt)?;
    let mut report = json!(receipt);
    report["next_action"] = json!(if receipt.status == "unknown" {
        "Reconcile identity and expiry with scoped inventory. Do not retry the mutation."
    } else {
        "verify"
    });
    Ok(report)
}

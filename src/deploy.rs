//! Stage only the selected artifact in an isolated directory. Neither Wrangler nor
//! a build step runs inside the user's project. Uploads stay outside MCP.
use crate::{lifecycle, runner, tools::Ctx};
use clap::Args;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    env, fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};
use time::OffsetDateTime;

#[derive(Args)]
pub struct New {
    #[arg(value_parser=["web","api","pipeline"])]
    kind: String,
    /// A new directory. Existing paths are never reused.
    directory: PathBuf,
    #[arg(long)]
    pub json: bool,
}
pub fn new_project(n: &New) -> Result<Value, String> {
    let (file, body) = match n.kind.as_str() {
        "web" => (
            "index.html",
            r#"<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>First release</title><style>body{margin:15vh auto;padding:2rem;max-width:40rem;font:1.2rem system-ui;color:#17364b;background:#effbf6}</style>
<h1>It works.</h1><p>Your first Stackpaca site is ready to edit.</p></html>
"#,
        ),
        "api" => (
            "worker.mjs",
            r#"export default {
  async fetch(request) {
    if (new URL(request.url).pathname !== "/health") {
      return new Response("Not found", { status: 404 });
    }
    return Response.json({ ok: true });
  }
};
"#,
        ),
        _ => (
            "worker.mjs",
            r#"// Hourly summary. Replace the sample input with your own data source.
// An optional D1 binding makes each time window safe to process twice.
export default {
  async scheduled(event, env) {
    const hour = Math.floor(event.scheduledTime / 3600000);
    const samples = [3, 5, 8];
    const total = samples.reduce((a, b) => a + b, 0);
    if (env.DB) {
      await env.DB.prepare("CREATE TABLE IF NOT EXISTS hourly (hour INTEGER PRIMARY KEY, total INTEGER)").run();
      await env.DB.prepare("INSERT OR REPLACE INTO hourly VALUES (?, ?)").bind(hour, total).run();
    }
    console.log(JSON.stringify({ hour, total }));
  }
};
"#,
        ),
    };
    fs::create_dir(&n.directory).map_err(|e| format!("Choose a new directory. {e}"))?;
    let path = n.directory.join(file);
    fs::File::create_new(&path)
        .and_then(|mut f| f.write_all(body.as_bytes()))
        .map_err(|e| e.to_string())?;
    let mut preview = vec![
        "stackpaca".to_string(),
        "deploy".into(),
        if n.kind == "web" { &n.directory } else { &path }
            .to_string_lossy()
            .into_owned(),
        "--name".into(),
        format!("my-{}", n.kind),
    ];
    if n.kind == "pipeline" {
        preview.extend(["--schedule".into(), "0 * * * *".into()]);
    }
    Ok(
        json!({"schema_version":1,"created":path,"preview_argv":preview,"next_action":format!("stackpaca start {} --json",n.kind)}),
    )
}

#[derive(Args)]
pub struct Deploy {
    /// A dedicated public directory with index.html, or a standalone Worker .mjs/.js file.
    #[arg(required_unless_present = "verify", conflicts_with = "verify")]
    path: Option<PathBuf>,
    /// A new Worker name. Existing Workers are never intentionally replaced.
    #[arg(long, requires = "path")]
    name: Option<String>,
    /// Cloudflare account ID. Otherwise use the environment or one unambiguous Wrangler login.
    #[arg(long, requires = "path")]
    account: Option<String>,
    /// UTC five-field cron for a scheduled module. Disables the public endpoint.
    #[arg(long, requires = "path")]
    schedule: Option<String>,
    /// Bind DB to a verified Stackpaca D1 operation ID in this account.
    #[arg(long, requires = "path")]
    d1: Option<String>,
    /// Check files and routing offline. No provider tools, login, or approval token.
    #[arg(long,requires="path",conflicts_with_all=["account","approve","d1"])]
    local: bool,
    /// Upload only this reviewed preview within ten minutes.
    #[arg(long, requires = "path")]
    approve: Option<String>,
    /// Check the active version against an existing deployment receipt.
    #[arg(long)]
    verify: Option<String>,
    #[arg(long)]
    pub json: bool,
}

fn now() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn account_id(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn name_ok(s: &str) -> bool {
    (1..=63).contains(&s.len())
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
// Restrict the adapter to a predictable numeric subset of Cloudflare cron.
// Fail before uploading a Worker whose trigger would be rejected.
fn valid_schedule(cron: &str) -> bool {
    let fields = cron.split(' ').collect::<Vec<_>>();
    let limits = [(0, 59), (0, 23), (1, 31), (1, 12), (1, 7)];
    if cron.len() > 80 || fields.len() != limits.len() {
        return false;
    }
    fields.into_iter().zip(limits).all(|(field, (lo, hi))| {
        let number = |s: &str| {
            s.parse::<u8>()
                .ok()
                .filter(|n| s.bytes().all(|b| b.is_ascii_digit()) && (lo..=hi).contains(n))
        };
        field.split(',').all(|part| {
            let range = if let Some((value, step)) = part.split_once('/') {
                if !step.bytes().all(|b| b.is_ascii_digit())
                    || !step.parse::<u8>().is_ok_and(|n| n > 0 && n <= hi)
                {
                    return false;
                }
                value
            } else {
                part
            };
            if range == "*" {
                return true;
            }
            if let Some((a, b)) = range.split_once('-') {
                return matches!((number(a),number(b)),(Some(a),Some(b)) if a<=b);
            }
            number(range).is_some()
        })
    })
}
fn version_id(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

struct Stage {
    dir: tempfile::TempDir,
    files: Vec<Value>,
    bytes: usize,
}
impl Stage {
    fn new() -> Result<Self, String> {
        Ok(Self {
            dir: tempfile::tempdir().map_err(|e| e.to_string())?,
            files: vec![],
            bytes: 0,
        })
    }
    fn copy(&mut self, src: &Path, relative: &str, depth: usize) -> Result<(), String> {
        if depth > 24 || self.files.len() >= 5000 {
            return Err("Artifact exceeds depth or file limit".into());
        }
        let meta = src.symlink_metadata().map_err(|_| "Cannot read artifact")?;
        let dst = self.dir.path().join(relative);
        if meta.is_dir() {
            fs::create_dir(&dst).map_err(|e| e.to_string())?;
            let mut children = fs::read_dir(src)
                .map_err(|_| "Cannot list artifact")?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| "Cannot list artifact")?;
            children.sort_by_key(|e| e.file_name());
            for item in children {
                let name = item
                    .file_name()
                    .into_string()
                    .map_err(|_| "Non UTF-8 path")?;
                if name.starts_with('.')
                    || name.chars().any(|c| c.is_control() || c == '\\')
                    || matches!(
                        name.to_ascii_lowercase().as_str(),
                        "node_modules"
                            | "package.json"
                            | "package-lock.json"
                            | "tsconfig.json"
                            | "wrangler.json"
                            | "credentials.json"
                            | "secrets.json"
                            | "service-account.json"
                            | "manifest.lock"
                            | "composer.json"
                            | "deno.json"
                    )
                {
                    return Err("Unsafe artifact entry. Select a dedicated public build without hidden files, dependencies or configuration.".into());
                }
                self.copy(&item.path(), &format!("{relative}/{name}"), depth + 1)?;
            }
            return Ok(());
        }
        if !meta.is_file() {
            return Err("Links and special files are never uploaded".into());
        }
        let ext = src
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if relative == "worker.mjs" {
            if !matches!(ext.as_str(), "mjs" | "js") {
                return Err("Select a bundled .mjs or .js Worker module".into());
            }
        } else if !matches!(
            ext.as_str(),
            "html"
                | "htm"
                | "js"
                | "mjs"
                | "css"
                | "svg"
                | "png"
                | "jpg"
                | "jpeg"
                | "ico"
                | "webp"
                | "avif"
                | "gif"
                | "woff"
                | "woff2"
                | "ttf"
                | "otf"
                | "wasm"
                | "json"
                | "xml"
                | "txt"
                | "webmanifest"
                | "mp4"
                | "mp3"
                | "pdf"
        ) {
            return Err("Unsupported static file. Remove sources, maps and private files from the public build.".into());
        }
        let mut bytes = vec![];
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NOFOLLOW);
        }
        options
            .open(src)
            .and_then(|f| f.take(25_000_001).read_to_end(&mut bytes))
            .map_err(|_| "Cannot read artifact file")?;
        self.bytes += bytes.len();
        if bytes.len() > 25_000_000 || self.bytes > 100_000_000 {
            return Err("Limit is 25 MB per file and 100 MB per upload".into());
        }
        let text = String::from_utf8_lossy(&bytes);
        if [
            "PRIVATE KEY-----",
            "AWS_SECRET_ACCESS_KEY=",
            "ghp_",
            "sk-proj-",
            "sk_live_",
            "postgres://",
            "postgresql://",
            "CLOUDFLARE_API_TOKEN=",
            "\"private_key\":",
        ]
        .iter()
        .any(|s| text.contains(s))
        {
            return Err("Possible embedded secret. Remove credentials from the artifact.".into());
        }
        fs::write(&dst, &bytes).map_err(|e| e.to_string())?;
        self.files
            .push(json!({"path":relative,"bytes":bytes.len(),"sha256":hash(&bytes)}));
        Ok(())
    }
    fn command(&self, args: &[&str], scope: Option<&str>) -> runner::Captured {
        let mut vars = vec![
            ("WRANGLER_SEND_METRICS".into(), "false".into()),
            (
                "CLOUDFLARE_LOAD_DEV_VARS_FROM_DOT_ENV".into(),
                "false".into(),
            ),
        ];
        if let Some(id) = scope {
            vars.push(("CLOUDFLARE_ACCOUNT_ID".into(), id.into()));
        }
        runner::capture_in(
            "wrangler",
            args,
            &vars,
            Duration::from_secs(120),
            Some(self.dir.path()),
        )
    }
    fn scope(&self, explicit: Option<String>) -> Result<String, String> {
        if let Some(id) = explicit.or_else(|| env::var("CLOUDFLARE_ACCOUNT_ID").ok()) {
            return if account_id(&id) {
                Ok(id)
            } else {
                Err("Expected a 32-hex account ID".into())
            };
        }
        let out = self.command(&["whoami"], None);
        let ids = out
            .stdout
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|v| account_id(v))
            .collect::<BTreeSet<_>>();
        if out.status != runner::RunStatus::Ok || out.truncated || ids.len() != 1 {
            return Err("Cannot select one account. Run stackpaca start web --check and specify --account ACCOUNT_ID from the dashboard.".into());
        }
        Ok(ids.first().unwrap().to_string())
    }
    fn absent(&self, name: &str, account: &str) -> Result<(), String> {
        let out = self.command(
            &["versions", "list", "--name", name, "--json"],
            Some(account),
        );
        if out.status == runner::RunStatus::Failed
            && !out.truncated
            && [&out.stderr, &out.stdout]
                .iter()
                .any(|s| s.contains("[code: 10007]"))
        {
            return Ok(());
        }
        if out.status == runner::RunStatus::Ok {
            return Err("Worker name is already in use. Choose another name.".into());
        }
        Err("Wrangler could not confirm the Worker is absent. Check account, login and permissions. Nothing uploaded.".into())
    }
    fn active(&self, name: &str, account: &str, expected: &str) -> bool {
        let out = self.command(
            &["deployments", "list", "--name", name, "--json"],
            Some(account),
        );
        if out.status != runner::RunStatus::Ok || out.truncated {
            return false;
        }
        let Ok(rows) = serde_json::from_str::<Vec<Value>>(&out.stdout) else {
            return false;
        };
        let Some(current) = rows.iter().max_by_key(|v| v["created_on"].as_str()) else {
            return false;
        };
        current["created_on"].is_string()
            && current["versions"].as_array().is_some_and(|v| {
                v.len() == 1
                    && v[0]["version_id"] == expected
                    && v[0]["percentage"].as_f64() == Some(100.0)
            })
    }
}

fn journal(ctx: &Ctx) -> Result<PathBuf, String> {
    Ok(ctx
        .config_path
        .parent()
        .ok_or("No config directory")?
        .join("deployments"))
}
fn write_record(path: &Path, record: &Value, create: bool) -> Result<(), String> {
    let dir = path.parent().ok_or("No receipt directory")?;
    let mut f = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    serde_json::to_writer(&mut f, record).map_err(|e| e.to_string())?;
    f.as_file().sync_all().map_err(|e| e.to_string())?;
    if create {
        f.persist_noclobber(path)
    } else {
        f.persist(path)
    }
    .map_err(|_| "Receipt unavailable or already used. Reconcile before retrying.")?;
    #[cfg(unix)]
    fs::File::open(dir)
        .and_then(|d| d.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(())
}
fn verify(ctx: &Ctx, id: &str, stage: &Stage) -> Result<Value, String> {
    if id.len() != 64 || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("Invalid deployment ID".into());
    }
    let raw = fs::read(journal(ctx)?.join(format!("{id}.json")))
        .map_err(|_| "Deployment receipt unavailable")?;
    let record: Value = serde_json::from_slice(&raw).map_err(|_| "Cannot parse receipt")?;
    let name = record["name"]
        .as_str()
        .filter(|s| name_ok(s))
        .ok_or("Invalid receipt")?;
    let account = record["account"]
        .as_str()
        .filter(|s| account_id(s))
        .ok_or("Invalid scope")?;
    if record["deployment_id"] != id {
        return Err("Receipt mismatch".into());
    }
    let version = record["version"].as_str().filter(|s| version_id(s));
    let verified = version.is_some_and(|v| stage.active(name, account, v));
    Ok(
        json!({"schema_version":1,"deployment_id":id,"name":name,"account":account,"version":version,"url":record["url"],"schedule":record["schedule"],"status":if verified{"active"}else{"unknown"},"verified":verified,"complete":verified,
        "next_action":if !verified{"Reconcile the version in Workers before retrying. A timeout may have created it."}else if record["schedule"].is_string(){"Check the UTC trigger and a completed run separately in Workers."}else{"Check the public URL and expected response separately before reporting success."}}),
    )
}
fn public_url(output: &str, name: &str) -> Option<String> {
    let prefix = format!("https://{name}.");
    output.split_whitespace().find_map(|s| {
        let s = s.trim_end_matches('/');
        s.strip_prefix(&prefix)?
            .strip_suffix(".workers.dev")
            .filter(|sub| name_ok(sub))
            .map(|_| s.to_string())
    })
}
pub fn deploy(ctx: &Ctx, opts: &Deploy) -> Result<Value, String> {
    if ctx.catalog.overrides.contains("cloudflare") {
        return Err("Deployment requires the built-in Cloudflare entry".into());
    }
    let mut stage = Stage::new()?;
    if let Some(id) = &opts.verify {
        return verify(ctx, id, &stage);
    }
    let src = opts.path.as_deref().ok_or("Select an artifact")?;
    let name = opts
        .name
        .as_deref()
        .filter(|s| name_ok(s))
        .ok_or("Use --name with 1–63 lowercase letters, digits or interior hyphens")?;
    let issued = if let Some(token) = &opts.approve {
        token
            .split_once('-')
            .and_then(|(s, _)| s.parse::<i64>().ok())
            .filter(|s| (*s >= now() - 600) && (*s <= now()))
            .ok_or("Expired or invalid preview. Review a new preview.")?
    } else {
        now()
    };
    let web = src.is_dir();
    if src.is_symlink() {
        return Err("Refusing a linked artifact".into());
    }
    if web {
        if opts.schedule.is_some() || opts.d1.is_some() {
            return Err("Database bindings and schedules require a Worker module".into());
        }
        if !src.join("index.html").is_file()
            || fs::canonicalize(src).ok() == env::current_dir().ok()
        {
            return Err("Select a dedicated static build directory containing index.html, separate from the working directory".into());
        }
        stage.copy(src, "public", 0)?;
    } else {
        stage.copy(src, "worker.mjs", 0)?;
        let js = fs::read_to_string(stage.dir.path().join("worker.mjs"))
            .map_err(|_| "Expected a text module")?;
        let handler = if opts.schedule.is_some() {
            "scheduled"
        } else {
            "fetch"
        };
        if !js.contains("export") || !js.contains(handler) {
            return Err(format!(
                "Select a standalone ES module with a {handler} handler"
            ));
        }
    }
    if opts
        .schedule
        .as_deref()
        .is_some_and(|cron| !valid_schedule(cron))
    {
        return Err("Use numeric five-field UTC cron, for example '0 * * * *'".into());
    }
    let mut config = json!({"name":name,"compatibility_date":"2025-09-01","workers_dev":opts.schedule.is_none(),"preview_urls":false,"send_metrics":false});
    if web {
        config["assets"] = json!({"directory":"./public"})
    } else {
        config["main"] = json!("worker.mjs")
    }
    if let Some(cron) = &opts.schedule {
        config["triggers"] = json!({"crons":[cron]});
    }
    let fingerprint = hash(&serde_json::to_vec(&stage.files).map_err(|e| e.to_string())?);
    if opts.local {
        return Ok(
            json!({"schema_version":1,"status":"local","config":config,"file_count":stage.files.len(),"bytes":stage.bytes,"file_manifest_sha256":fingerprint,
        "next_action":"Inspect the contents, test your build and run stackpaca start for this goal. Omit --local for Wrangler validation and a scoped preview."}),
        );
    }
    let account = stage.scope(opts.account.clone())?;
    config["account_id"] = json!(account);
    if let Some(id) = &opts.d1 {
        let db = lifecycle::verify(ctx, id)?;
        if db["scope"] != account
            || db["verified"] != true
            || !db["binding"]["d1_databases"].is_array()
        {
            return Err("Expected a verified D1 receipt from this account".into());
        }
        config["d1_databases"] = db["binding"]["d1_databases"].clone();
    }
    // Wrangler must not pick up any project or user-provided build scripts.
    fs::write(stage.dir.path().join("wrangler.json"), config.to_string())
        .map_err(|e| e.to_string())?;
    let mut args = vec!["deploy", "--config", "wrangler.json"];
    if !web {
        args.push("--no-bundle")
    }
    args.push("--dry-run");
    let dry = stage.command(&args, Some(&account));
    if dry.status != runner::RunStatus::Ok || dry.truncated {
        return Err("Wrangler dry run failed. Check your build, schedule and Wrangler version. Nothing uploaded.".into());
    }
    args.pop();
    let details = json!({"schema_version":1,"config":config,"issued_at":issued,"file_manifest_sha256":fingerprint,"action":"create_worker","d1_operation":opts.d1});
    let id = hash(details.to_string().as_bytes());
    let token = format!("{issued}-{id}");
    if opts.approve.as_ref().is_some_and(|s| s != &token) {
        return Err("Deployment differs from the reviewed preview. Review again.".into());
    }
    let dir = journal(ctx)?;
    let path = dir.join(format!("{id}.json"));
    let _lock = if opts.approve.is_some() {
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join(".lock"))
            .map_err(|e| e.to_string())?;
        lock.try_lock().map_err(|_| "A deployment is in flight")?;
        if path.try_exists().map_err(|e| e.to_string())? {
            return verify(ctx, &id, &stage);
        }
        Some(lock)
    } else {
        None
    };
    stage.absent(name, &account)?;
    if opts.approve.is_none() {
        return Ok(
            json!({"schema_version":1,"status":"review","plan":details,"deployment_id":id,"approve":token,"expires_at":issued+600,
          "files":stage.files.iter().take(50).collect::<Vec<_>>(),"file_count":stage.files.len(),"manifest_truncated":stage.files.len()>50,"bytes":stage.bytes,
          "exposure":if opts.schedule.is_some(){"Scheduled execution in UTC. Public endpoint and previews disabled."}else{"Public workers.dev endpoint. Anyone can access the site or invoke the handler."},
          "cost":"Unverified. Check active plan, quotas, execution time, requests and any bound services. No spending cap.",
          "pricing":"https://developers.cloudflare.com/workers/platform/pricing/",
          "cleanup":"Verify ownership and remove the Worker and its triggers in the Cloudflare dashboard. Bound databases persist separately.",
          "next_action":"Review all selected files, target, access, costs and cleanup. Only after explicit approval repeat the identical command with --approve TOKEN."}),
        );
    }
    if now() > issued + 600 {
        return Err("Preview expired. Review again.".into());
    }
    let mut record = json!({"deployment_id":id,"name":name,"account":account,"schedule":opts.schedule,"status":"unknown","plan":details});
    write_record(&path, &record, true)?;
    let out = stage.command(&args, Some(&account));
    if out.status == runner::RunStatus::Ok && !out.truncated {
        let version = out
            .stdout
            .lines()
            .filter_map(|s| s.trim().strip_prefix("Current Version ID:"))
            .map(str::trim)
            .find(|s| version_id(s));
        record["version"] = json!(version);
        if opts.schedule.is_none() {
            record["url"] = json!(public_url(&out.stdout, name));
        }
        write_record(&path, &record, false)?;
    }
    let result = verify(ctx, &id, &stage)?;
    record["status"] = result["status"].clone();
    write_record(&path, &record, false)?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::valid_schedule;

    #[test]
    fn restrict_cron_before_any_upload() {
        for good in ["0 * * * *", "0 9 * * 2-6", "*/5 8-18 1,2 1-3 *"] {
            assert!(valid_schedule(good), "{good}");
        }
        for bad in [
            "",
            "0 0 * *",
            "* * * * * *",
            "60 8 * * *",
            "0 24 * * *",
            "*/0 * * * *",
            "1 * * * 9",
            "* 8-1 * * *",
            "* * * * *\n",
        ] {
            assert!(!valid_schedule(bad), "{bad}");
        }
    }
}

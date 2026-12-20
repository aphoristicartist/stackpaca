//! Read-only checks across providers: authentication status and resource inventory.
//! Queries are defined in the catalog and run concurrently with per-query timeouts.
use crate::{
    catalog::{Catalog, Provider},
    config::{AccountState, Config},
    redact,
    runner::{self, RunStatus},
};
use serde::Serialize;
use serde_json::{Value, json};
use std::{thread, time::Duration};

pub const SCHEMA_VERSION: u32 = 3;
const MAX_PARALLEL: usize = 6;
const MAX_FANOUT: usize = 100;

fn gap(p: &Provider, resource: &str, reason: &str) -> Entry {
    Entry {
        provider: p.id.clone(),
        resource: resource.into(),
        status: "skipped",
        exit_code: None,
        data: None,
        error: Some(reason.into()),
        truncated: false,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub provider: String,
    pub resource: String,
    pub status: &'static str,
    pub exit_code: Option<i32>,
    pub data: Option<Value>,
    pub error: Option<String>,
    pub truncated: bool,
}

/// Run one inventory query and interpret its output.
fn run_query(
    p: &Provider,
    resource: &str,
    args: &[String],
    json_required: bool,
    expect_array: bool,
    vars: &[(String, String)],
    timeout: u64,
) -> Entry {
    let bin = &p.cli.as_ref().expect("inventory needs a CLI").bin;
    let mut args = args.to_vec();
    for arg in &mut args {
        if arg == "{compartment}" {
            let value = std::env::var("STACKPACA_OCI_COMPARTMENT_ID")
                .or_else(|_| std::env::var("FREECLOUD_OCI_COMPARTMENT_ID"))
                .ok()
                .or_else(|| {
                    [
                        "STACKPACA_OCI_COMPARTMENT_ID",
                        "FREECLOUD_OCI_COMPARTMENT_ID",
                    ]
                    .iter()
                    .find_map(|key| {
                        vars.iter()
                            .rev()
                            .find(|(k, _)| k == key)
                            .map(|(_, v)| v.clone())
                    })
                });
            let Some(id) = value.filter(|id| {
                id.starts_with("ocid1.")
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
            }) else {
                return gap(
                    p,
                    resource,
                    "Set STACKPACA_OCI_COMPARTMENT_ID to a compartment OCID for this inventory.",
                );
            };
            *arg = id;
        }
    }
    let out = runner::capture(bin, &args, vars, Duration::from_secs(timeout));
    let mut entry = Entry {
        provider: p.id.clone(),
        resource: resource.to_string(),
        status: out.status.as_str(),
        exit_code: out.exit_code,
        data: None,
        error: out.error.clone(),
        truncated: out.truncated,
    };
    match out.status {
        RunStatus::Ok => match serde_json::from_str::<Value>(&out.stdout) {
            Ok(value) if expect_array && !value.is_array() => {
                entry.status = "failed";
                entry.error = Some("Expected a JSON list".into());
            }
            Ok(value) => entry.data = Some(value),
            Err(_) if json_required => {
                entry.status = "failed";
                entry.error = Some(
                    "Expected JSON; the provider may need authentication, a selected project or organization, or other configuration"
                        .into(),
                );
            }
            Err(_) => entry.data = Some(Value::String(out.stdout)),
        },
        RunStatus::Failed if entry.error.is_none() => {
            let diagnostic = diagnostic(&out.stdout, &out.stderr);
            entry.error = Some(if diagnostic.is_empty() {
                "Command failed without diagnostic output".into()
            } else {
                diagnostic
            });
        }
        _ => {}
    }
    if let Some(data) = entry.data.as_mut() {
        let more = [
            "NextToken",
            "nextToken",
            "nextPageToken",
            "next_page_token",
            "nextCursor",
        ]
        .iter()
        .any(|k| {
            data.get(*k)
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
        });
        let limited = args.windows(2).any(|a| {
            matches!(a[0].as_str(), "--limit" | "--max-results")
                && a[1]
                    .parse::<usize>()
                    .is_ok_and(|n| data.as_array().is_some_and(|a| a.len() >= n))
        });
        if more || limited || out.truncated {
            entry.status = "partial";
            entry.error =
                Some("Output may be incomplete. Narrow the scope or fetch further pages.".into());
        }
        redact::value(data);
    }
    entry.error = entry.error.map(|e| redact::text(&e));
    entry
}

fn collect(p: &Provider, vars: &[(String, String)], timeout: u64) -> Vec<Entry> {
    let Some(cli) = &p.cli else { return Vec::new() };
    let mut entries: Vec<Entry> = Vec::new();
    for q in &cli.inventory {
        if let Some(each) = &q.each {
            let Some(list) = entries
                .iter()
                .find(|e| e.resource == each.from && e.status == "ok")
                .and_then(|e| e.data.as_ref())
                .and_then(Value::as_array)
                .cloned()
            else {
                entries.push(gap(p, &q.resource, "Missing or incomplete parent query"));
                continue;
            };
            if list.len() > MAX_FANOUT {
                entries.push(gap(p, &q.resource, "Fan-out limit exceeded"));
            }
            for record in list.iter().take(MAX_FANOUT) {
                let item = match record.get(&each.field) {
                    Some(Value::String(s))
                        if !s.is_empty() && !s.starts_with('-') && s != "[redacted]" =>
                    {
                        s.clone()
                    }
                    Some(Value::Number(n)) => n.to_string(),
                    _ => {
                        entries.push(gap(p, &q.resource, "Parent item missing a usable ID"));
                        continue;
                    }
                };
                let args: Vec<String> = q.args.iter().map(|a| a.replace("{item}", &item)).collect();
                let resource = q.resource.replace("{item}", &item);
                entries.push(run_query(
                    p,
                    &resource,
                    &args,
                    q.json,
                    q.expect_array,
                    vars,
                    timeout,
                ));
            }
        } else {
            entries.push(run_query(
                p,
                &q.resource,
                &q.args,
                q.json,
                q.expect_array,
                vars,
                timeout,
            ));
        }
    }
    entries
}

/// Providers selected for inventory or status.
/// Explicit ids must exist. Otherwise the default is providers with a recorded account or
/// an installed CLI, or every eligible provider with `all`.
pub fn select<'a>(
    catalog: &'a Catalog,
    config: &Config,
    ids: &[String],
    all: bool,
    eligible: impl Fn(&Provider) -> bool,
    what: &str,
) -> Result<Vec<&'a Provider>, String> {
    if !ids.is_empty() {
        let mut selected: Vec<&Provider> = Vec::new();
        for id in ids {
            let p = catalog.get(id)?;
            if !catalog.trusted(p) {
                return Err(format!(
                    "Untrusted provider override {}. Review providers.d before opting in with STACKPACA_TRUST_EXTENSIONS=1.",
                    p.id
                ));
            }
            if !eligible(p) {
                let supported: Vec<&str> = catalog
                    .providers
                    .iter()
                    .filter(|p| eligible(p))
                    .map(|p| p.id.as_str())
                    .collect();
                return Err(format!(
                    "No {what} adapter for '{}'; supported: {}",
                    p.id,
                    supported.join(", ")
                ));
            }
            if !selected.iter().any(|s| s.id == p.id) {
                selected.push(p);
            }
        }
        return Ok(selected);
    }
    Ok(catalog
        .providers
        .iter()
        .filter(|p| eligible(p) && catalog.trusted(p))
        .filter(|p| {
            if all || config.accounts.get(&p.id) == Some(&AccountState::Have) {
                return true;
            }
            // Product entries (App Engine, Workers KV) are covered by their account entry unless
            // recorded on their own: their APIs are often not enabled and would only add failures.
            let covered_by_parent = p
                .parent
                .as_deref()
                .and_then(|id| catalog.find(id))
                .is_some_and(&eligible);
            let key_set = p
                .api
                .as_ref()
                .and_then(|a| a.key_env.as_deref())
                .is_some_and(|var| std::env::var_os(var).is_some_and(|v| !v.is_empty()));
            !covered_by_parent
                && (config.state(catalog, p) == AccountState::Have
                    || key_set
                    || p.cli
                        .as_ref()
                        .is_some_and(|c| runner::which(&c.bin).is_some()))
        })
        .collect())
}

pub fn has_inventory(p: &Provider) -> bool {
    p.cli.as_ref().is_some_and(|c| !c.inventory.is_empty())
}

/// Build a versioned report: `{schema_version, complete, results: [...]}`.
pub fn report(
    catalog: &Catalog,
    config: &Config,
    ids: &[String],
    all: bool,
    timeout: u64,
) -> Result<Value, String> {
    let selected = select(catalog, config, ids, all, has_inventory, "inventory")?;
    let mut entries = Vec::new();
    for group in selected.chunks(MAX_PARALLEL) {
        thread::scope(|scope| {
            let jobs: Vec<_> = group
                .iter()
                .map(|&p| {
                    let vars = config.provider_env(catalog, p);
                    (p, scope.spawn(move || collect(p, &vars, timeout)))
                })
                .collect();
            for (p, h) in jobs {
                entries.extend(
                    h.join()
                        .unwrap_or_else(|_| vec![gap(p, "worker", "Inventory worker failed")]),
                );
            }
        });
    }
    let gaps = entries
        .iter()
        .filter(|e| e.status != "ok" || e.truncated)
        .count();
    let complete = !entries.is_empty() && gaps == 0;
    let state = if entries.is_empty() {
        "no_checks"
    } else if complete {
        "complete"
    } else {
        "partial"
    };
    Ok(
        json!({"schema_version": SCHEMA_VERSION, "complete": complete,
        "coverage":{"state":state, "requested":ids, "selected":selected.iter().map(|p|&p.id).collect::<Vec<_>>(),
            "queries":entries.len(),"gaps":gaps,"scope":"Listed queries in active provider contexts only. Missing resource types and other regions are unknown."},
        "results": entries}),
    )
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthStatus {
    pub provider: String,
    pub name: String,
    pub account: AccountState,
    pub checked_via: String,
    /// Executable or API key variable that was checked.
    pub via: String,
    pub installed: bool,
    /// ok, failed, timeout, unavailable, not_installed, no_check or no_key.
    pub auth: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

pub fn has_auth_check(p: &Provider) -> bool {
    p.cli.as_ref().is_some_and(|c| !c.whoami.is_empty())
        || p.api
            .as_ref()
            .is_some_and(|a| a.key_env.is_some() && a.models_path.is_some())
}

fn check_cli(
    p: &Provider,
    vars: &[(String, String)],
    timeout: u64,
) -> (bool, &'static str, Option<String>) {
    let cli = p.cli.as_ref().expect("checked by caller");
    if runner::which(&cli.bin).is_none() {
        return (false, "not_installed", None);
    }
    if cli.whoami.is_empty() {
        return (true, "no_check", None);
    }
    // Only the status and a one-line diagnostic are reported: whoami output can contain
    // account details, which are not needed to decide whether a login works.
    let out = runner::capture(&cli.bin, &cli.whoami, vars, Duration::from_secs(timeout));
    let combined = format!("{}\n{}", out.stdout, out.stderr);
    if out.status == RunStatus::Ok
        && let Some(pattern) = &cli.whoami_fail
        && combined
            .to_ascii_lowercase()
            .contains(&pattern.to_ascii_lowercase())
    {
        return (true, "failed", Some(runner::first_line(pattern, 120)));
    }
    let detail = match out.status {
        RunStatus::Ok => None,
        _ => Some(
            out.error
                .clone()
                .filter(|e| !e.is_empty())
                .unwrap_or_else(|| diagnostic(&out.stdout, &out.stderr)),
        ),
    };
    (true, out.status.as_str(), detail)
}

/// One line explaining a failure. Some CLIs print the real error on stdout and only a
/// terse `Abort:` on stderr, so both streams are searched for an error-like line first.
fn diagnostic(stdout: &str, stderr: &str) -> String {
    const HINTS: &[&str] = &[
        "error",
        "expired",
        "not logged",
        "not authenticated",
        "unauthorized",
        "forbidden",
        "invalid",
        "denied",
        "not found",
    ];
    let lines: Vec<&str> = stderr
        .lines()
        .chain(stdout.lines())
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let line = lines
        .iter()
        .find(|l| {
            let l = l.to_ascii_lowercase();
            HINTS.iter().any(|h| l.contains(h))
        })
        .map(|l| l.to_string())
        .unwrap_or_else(|| lines.iter().take(2).copied().collect::<Vec<_>>().join(" "));
    runner::first_line(&redact::text(&line), 200)
}

fn check_api(p: &Provider, timeout: u64) -> (String, bool, &'static str, Option<String>) {
    let api = p.api.as_ref().expect("checked by caller");
    let var = api.key_env.clone().unwrap_or_default();
    let Some(key) = std::env::var(&var).ok().filter(|k| !k.is_empty()) else {
        return (
            var,
            false,
            "no_key",
            Some(format!(
                "Set {} to check this API",
                api.key_env.as_deref().unwrap_or("its key")
            )),
        );
    };
    let url = format!(
        "{}{}",
        api.base_url.trim_end_matches('/'),
        api.models_path.as_deref().unwrap_or("/models")
    );
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout)))
        .http_status_as_error(false)
        .build()
        .into();
    let header = api.auth_header.as_deref().unwrap_or("bearer");
    let request = agent.get(&url);
    let request = if header.eq_ignore_ascii_case("bearer") {
        request.header("Authorization", &format!("Bearer {key}"))
    } else {
        request.header(header, &key)
    };
    match request.call() {
        Ok(response) if response.status().is_success() => (var, true, "ok", None),
        Ok(response) => (
            var,
            true,
            "failed",
            Some(format!("HTTP {}", response.status().as_u16())),
        ),
        Err(ureq::Error::Timeout(_)) => (var, true, "timeout", None),
        Err(e) => (
            var,
            true,
            "failed",
            Some(runner::first_line(&e.to_string(), 160)),
        ),
    }
}

/// Check authentication for the selected providers. Read-only.
pub fn status(
    catalog: &Catalog,
    config: &Config,
    ids: &[String],
    all: bool,
    timeout: u64,
) -> Result<Vec<AuthStatus>, String> {
    let mut selected = select(
        catalog,
        config,
        ids,
        all,
        |p| {
            has_auth_check(p)
                || (!ids.is_empty()
                    && p.parent
                        .as_deref()
                        .and_then(|id| catalog.find(id))
                        .is_some_and(has_auth_check))
        },
        "status",
    )?;
    if ids.is_empty() {
        // A product entry shares its parent's login; check the account once.
        selected.retain(|p| {
            p.parent
                .as_deref()
                .and_then(|parent| catalog.find(parent))
                .is_none_or(|parent| !has_auth_check(parent))
        });
    }
    let mut results = Vec::new();
    for group in selected.chunks(MAX_PARALLEL) {
        let batch = thread::scope(|scope| {
            let handles: Vec<_> = group
                .iter()
                .map(|&requested| {
                    let p = catalog
                        .auth_provider(requested)
                        .expect("selected auth check");
                    let vars = config.provider_env(catalog, p);
                    let account = config.state(catalog, requested);
                    scope.spawn(move || {
                        let (via, installed, auth, detail) = if !catalog.trusted(p) {
                            (
                                String::new(),
                                false,
                                "unavailable",
                                Some("Untrusted parent provider".into()),
                            )
                        } else if let Some(cli) = &p.cli
                            && !cli.whoami.is_empty()
                        {
                            let (installed, auth, detail) = check_cli(p, &vars, timeout);
                            (cli.bin.clone(), installed, auth, detail)
                        } else {
                            check_api(p, timeout)
                        };
                        AuthStatus {
                            provider: requested.id.clone(),
                            checked_via: p.id.clone(),
                            name: requested.name.clone(),
                            account,
                            via,
                            installed,
                            auth,
                            detail,
                        }
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| {
                    h.join()
                        .map_err(|_| "Authentication worker failed".to_string())
                })
                .collect::<Result<Vec<_>, _>>()
        })?;
        results.extend(batch);
    }
    Ok(results)
}

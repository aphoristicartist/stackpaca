//! Narrow registrations. Never merge arbitrary JSON into a user's host config.
use crate::{runner, skill, tools::Ctx};
use clap::{Args, ValueEnum};
use serde_json::{Value, json};
use std::{env, fs, time::Duration};

#[derive(Clone, Copy, ValueEnum, Debug)]
pub enum Host {
    Codex,
    Claude,
}
impl Host {
    fn bin(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
        }
    }
    fn claude(self) -> bool {
        matches!(self, Self::Claude)
    }
    fn configured(self, name: &str) -> Result<Value, String> {
        let file = if self.claude() {
            if env::var_os("CLAUDE_CONFIG_DIR").is_some_and(|v| !v.is_empty()) {
                skill::home("CLAUDE_CONFIG_DIR", ".claude")?.join(".claude.json")
            } else {
                dirs::home_dir()
                    .ok_or("No home directory")?
                    .join(".claude.json")
            }
        } else {
            skill::home("CODEX_HOME", ".codex")?.join("config.toml")
        };
        if file.is_symlink() {
            return Err("Linked host config. Register manually.".into());
        }
        let raw = match fs::read_to_string(file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Value::Null),
            Err(_) => return Err("Cannot inspect host config".into()),
            Ok(s) => s,
        };
        let bad = "Cannot parse host config. Inspect it locally.";
        let (v, key) = if self.claude() {
            (
                serde_json::from_str::<Value>(&raw).map_err(|_| bad)?,
                "mcpServers",
            )
        } else {
            let parsed: toml::Value = toml::from_str(&raw).map_err(|_| bad)?;
            (
                serde_json::to_value(parsed).map_err(|_| bad)?,
                "mcp_servers",
            )
        };
        if !v.is_object() || (!v[key].is_null() && !v[key].is_object()) {
            return Err(bad.into());
        }
        Ok(v[key][name].clone())
    }
    fn register(
        self,
        name: &str,
        url: Option<&str>,
        preview: bool,
    ) -> Result<&'static str, String> {
        let exe = env::current_exe().map_err(|e| e.to_string())?;
        let exe = exe.to_str().ok_or("CLI path must be UTF-8")?;
        let matches = |v: &Value| {
            v["enabled"] != false
                && match url {
                    Some(url) => {
                        v["url"] == url
                            && v["command"].is_null()
                            && (!self.claude() || v["type"] == "http")
                    }
                    None => {
                        v["command"] == exe
                            && v["args"] == json!(["mcp", "--read-only"])
                            && v["url"].is_null()
                    }
                }
        };
        let old = self.configured(name)?;
        if !old.is_null() {
            return Ok(if matches(&old) { "current" } else { "conflict" });
        }
        if runner::which(self.bin()).is_none() {
            return Ok("missing_host");
        }
        if preview {
            return Ok("would_register");
        }
        let mut args = vec!["mcp", "add"];
        if self.claude() {
            args.extend([
                "--scope",
                "user",
                "--transport",
                if url.is_some() { "http" } else { "stdio" },
            ]);
        }
        args.push(name);
        if let Some(url) = url {
            if !self.claude() {
                args.push("--url");
            }
            args.push(url);
        } else {
            args.extend(["--", exe, "mcp", "--read-only"])
        }
        let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        // OAuth can outlive the registration. Inspect the entry even on timeout.
        let _ = runner::capture_in(
            self.bin(),
            &args,
            &[],
            Duration::from_secs(if url.is_some() { 90 } else { 20 }),
            Some(dir.path()),
        );
        Ok(if matches(&self.configured(name)?) {
            "registered"
        } else {
            "unverified"
        })
    }
}
#[derive(Args)]
pub struct Init {
    /// Default to all detected hosts. Use one host to limit integration.
    #[arg(long)]
    host: Option<Host>,
    /// Preview without changing files or invoking host CLIs.
    #[arg(long)]
    dry_run: bool,
    /// Install only the progressive skill.
    #[arg(long)]
    no_mcp: bool,
    #[arg(long)]
    pub json: bool,
}
pub fn init(opts: &Init) -> Result<Value, String> {
    let mut results = vec![];
    let mut complete = true;
    for host in [Host::Codex, Host::Claude] {
        if opts.host.map_or_else(
            || runner::which(host.bin()).is_none(),
            |h| h.bin() != host.bin(),
        ) {
            continue;
        }
        let root = skill::root(host.claude())?;
        let skill = skill::install_at(&root, opts.dry_run, false)?;
        let mcp = if opts.no_mcp {
            "skipped"
        } else {
            host.register("stackpaca", None, opts.dry_run)?
        };
        complete &= matches!(mcp, "skipped" | "registered" | "would_register" | "current");
        results.push(json!({"host":host.bin(),"skill":skill,"path":root,"mcp":mcp,"invoke":if host.claude(){"/stackpaca"}else{"$stackpaca"}}));
    }
    if results.is_empty() {
        return Err("Install Claude Code or Codex first, or select --host codex or --host claude with --no-mcp for skill-only setup.".into());
    }
    let next = if results.iter().any(|h| h["mcp"] == "missing_host") {
        "Install the selected host CLI and make it available on PATH, or rerun stackpaca init with --no-mcp for skill-only setup."
    } else if results.iter().any(|h| h["mcp"] == "unverified") {
        "Check the host's MCP settings for stackpaca mcp --read-only. Registration could not be verified."
    } else if !complete {
        "Existing conflicting entries are preserved. Check the indicated host's MCP settings for stackpaca mcp --read-only, then rerun init."
    } else if opts.dry_run
        && results
            .iter()
            .any(|h| h["mcp"] == "would_register" || h["skill"] == "would_install")
    {
        "Repeat your init command without --dry-run to install."
    } else if opts.dry_run {
        "Selected integrations are current. Start a new session if you just installed them."
    } else {
        "Start a new session. Ask your agent to use Stackpaca to deploy ./dist and stop at the approval step."
    };
    Ok(
        json!({"schema_version":1,"hosts":results,"complete":complete,"dry_run":opts.dry_run,"next_action":next}),
    )
}

#[derive(Args)]
pub struct Extend {
    /// Omit to discover the available capabilities.
    capability: Option<String>,
    /// The non-secret Supabase project reference, never an API key.
    #[arg(long)]
    project: Option<String>,
    #[arg(long)]
    host: Option<Host>,
    /// Register one remote MCP in the selected host's user profile.
    #[arg(long,requires_all=["host","capability"])]
    run: bool,
    #[arg(long)]
    pub json: bool,
}

pub fn extensions() -> Value {
    json!([
        {"id":"docs","provider":"cloudflare","url":"https://docs.mcp.cloudflare.com/mcp","purpose":"Search current Cloudflare documentation","exposure":"Public documentation service receives search terms. Omit private code and credentials."},
        {"id":"browser","provider":"cloudflare-browser-run","url":"https://browser.mcp.cloudflare.com/mcp","purpose":"Render a public page, extract text or take a screenshot","exposure":"Remote browser receives URLs and page content. Use public test data. Browser time can be billed."},
        {"id":"search","provider":"tavily","url":"https://mcp.tavily.com/mcp/","purpose":"Search the public web and return sources with Tavily","exposure":"Tavily receives queries and URLs. Its tools include crawling and research. Use public inputs and limit credit consumption."},
        {"id":"extract","provider":"firecrawl","url":"https://mcp.firecrawl.dev/v2/mcp-oauth","purpose":"Extract readable content from public pages with Firecrawl","exposure":"Firecrawl receives URLs and page content. The server also offers search and crawling. Restrict scope and page count, and review credits before use."},
        {"id":"sandbox","provider":"cloudflare","url":"https://containers.mcp.cloudflare.com/mcp","purpose":"Run code in a remote development container","exposure":"Remote execution can access uploaded files and the network. Isolate test data. Check eligibility and billing before use. Budget for paid compute."},
        {"id":"database","provider":"supabase","url":"https://mcp.supabase.com/mcp?project_ref=PROJECT&read_only=true&features=database","purpose":"Inspect a single development database","exposure":"Read-only SQL can disclose rows to the model. Use a non-production project. Queries consume quota."}
    ])
}
pub fn extend(ctx: &Ctx, opts: &Extend) -> Result<Value, String> {
    let Some(id) = opts.capability.as_deref() else {
        if opts.project.is_some() {
            return Err("Use --project only with database".into());
        }
        return Ok(
            json!({"schema_version":1,"extensions":extensions(),"next_action":"Preview one with stackpaca extend ID. Registration grants access across the selected host's user profile."}),
        );
    };
    let mut spec = extensions()
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["id"] == id)
        .cloned()
        .ok_or("Unknown extension. Run stackpaca extend.")?;
    let mut name = format!("stackpaca-{id}");
    if id == "database" {
        let project = opts
            .project
            .as_deref()
            .filter(|s| {
                s.len() == 20
                    && s.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            })
            .ok_or("Supply the 20-character development project reference with --project")?;
        spec["url"] = json!(spec["url"].as_str().unwrap().replace("PROJECT", project));
        name.push('-');
        name.push_str(project);
    } else if opts.project.is_some() {
        return Err("Use --project only with database".into());
    }
    let provider = ctx.catalog.get(spec["provider"].as_str().unwrap())?;
    if ctx.catalog.overrides.contains(&provider.id) {
        return Err("Cannot use an overridden extension provider".into());
    }
    let state = if let Some(host) = opts.host {
        host.register(&name, spec["url"].as_str(), !opts.run)?
    } else {
        "preview"
    };
    let ok = matches!(
        state,
        "current" | "registered" | "would_register" | "preview"
    );
    let next = if opts.host.is_none() {
        "Choose --host claude or --host codex to preview the user registration before using --run."
            .to_string()
    } else if state == "missing_host" {
        "Install the selected host CLI and make it available on PATH before registering this extension.".into()
    } else if !ok {
        "Inspect the selected host's registration. Conflicting entries are preserved.".to_string()
    } else if !opts.run {
        format!(
            "After reviewing exposure and cost, run stackpaca extend {id}{} --host {} --run",
            opts.project
                .as_ref()
                .map(|s| format!(" --project {s}"))
                .unwrap_or_default(),
            opts.host.map(Host::bin).unwrap_or("codex")
        )
    } else if id == "docs" {
        "Restart the host and try a public documentation query.".into()
    } else if matches!(opts.host, Some(Host::Claude)) {
        "Use /mcp in Claude Code to review permissions and connect.".into()
    } else {
        format!(
            "Review permissions with codex mcp login {name}. Reopen Codex and test with non-sensitive data."
        )
    };
    Ok(
        json!({"schema_version":1,"extension":spec,"name":name,"host":opts.host.map(Host::bin),"registration":state,"scope":"user","complete":ok,"auth_verified":false,"signup":provider.signup,"pricing":if id=="sandbox"{Some("https://developers.cloudflare.com/containers/pricing/")}else{provider.pricing.as_deref()},"next_action":next}),
    )
}

//! `stackpaca agent`: an agent loop that plans and runs infrastructure tasks with
//! stackpaca's tools. Two engines:
//! - `api`: a manual tool-use loop on the Claude Messages API (raw HTTP; Rust has no SDK).
//!   Tools run locally, so provider CLIs keep using the user's own logins.
//! - `claude-code`: starts Claude Code with stackpaca attached as an MCP server.
use crate::{
    config::AccountState,
    runner,
    tools::{self, Ctx},
};
use serde_json::{Value, json};
use std::{
    env,
    io::{self, BufRead, IsTerminal, Write},
    process::{Command, ExitCode},
    thread,
    time::Duration,
};

pub const DEFAULT_MODEL: &str = "claude-opus-5-5";
const API_VERSION: &str = "2026-10-21";
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";
const MAX_TOKENS: u32 = 16_000;

const AGENT_PROMPT: &str = "Use Stackpaca tools. Give the user the exact login command when needed. Stop if they decline an action. Report verified results, cost, unresolved checks and who owns cleanup.";

/// Claude Code built-in tools kept with `--read-only`: they read local files and change nothing.
const READ_ONLY_BUILTINS: &str = "Read,Glob,Grep";

pub struct Options {
    pub task: String,
    pub engine: String,
    /// None means DEFAULT_MODEL for the API engine and Claude Code's own default.
    pub model: Option<String>,
    pub effort: String,
    pub yes: bool,
    pub read_only: bool,
    pub max_turns: u32,
    pub once: bool,
}

/// A compact snapshot of what is ready, sent with the first user message.
fn snapshot(ctx: &Ctx) -> String {
    let have: Vec<&str> = ctx
        .catalog
        .providers
        .iter()
        .filter(|p| p.parent.is_none() && ctx.config.state(&ctx.catalog, p) == AccountState::Have)
        .map(|p| p.id.as_str())
        .collect();
    let mut installed: Vec<&str> = ctx
        .catalog
        .providers
        .iter()
        .filter(|p| tools::cli_installed(p))
        .filter_map(|p| p.cli.as_ref().map(|c| c.bin.as_str()))
        .collect();
    installed.sort();
    installed.dedup();
    format!(
        "Context snapshot (local records, not verified logins): accounts recorded as have: {}. Installed provider CLIs: {}. Catalog size: {} providers. Platform: {} {}.",
        if have.is_empty() {
            "none".into()
        } else {
            have.join(", ")
        },
        if installed.is_empty() {
            "none".into()
        } else {
            installed.join(", ")
        },
        ctx.catalog.providers.len(),
        env::consts::OS,
        env::consts::ARCH
    )
}

fn resolve_engine(requested: &str) -> Result<&'static str, String> {
    let has_key =
        env::var_os("ANTHROPIC_API_KEY").is_some() || env::var_os("ANTHROPIC_AUTH_TOKEN").is_some();
    match requested {
        "api" => Ok("api"),
        "claude-code" => Ok("claude-code"),
        "auto" if has_key => Ok("api"),
        "auto" if runner::which("claude").is_some() => Ok("claude-code"),
        "auto" if runner::which("ant").is_some() => Ok("api"),
        "auto" => Err("No agent engine available. Set ANTHROPIC_API_KEY (https://platform.claude.com/settings/keys), log in with `ant auth login`, or install Claude Code (`claude`). You can also connect any MCP client to `stackpaca mcp`.".into()),
        other => Err(format!("Unknown engine '{other}'; use auto, api or claude-code")),
    }
}

pub fn run(ctx: Ctx, options: Options) -> Result<ExitCode, String> {
    match resolve_engine(&options.engine)? {
        "claude-code" => run_claude_code(&ctx, &options),
        _ => run_api(ctx, options),
    }
}

fn run_claude_code(ctx: &Ctx, options: &Options) -> Result<ExitCode, String> {
    if runner::which("claude").is_none() {
        return Err("Claude Code (`claude`) is not installed or not on PATH.".into());
    }
    let exe = env::current_exe().map_err(|e| format!("Cannot locate stackpaca: {e}"))?;
    let mut server_args = vec!["mcp".to_string()];
    if options.read_only {
        server_args.push("--read-only".into());
    }
    let config = json!({"mcpServers": {"stackpaca": {"type": "stdio", "command": exe, "args": server_args}}});
    let allowed: Vec<String> = tools::definitions(tools::Access::for_agent(options.read_only))
        .iter()
        .filter(|t| t.read_only || options.yes)
        .map(|t| format!("mcp__stackpaca__{}", t.name))
        .collect();
    let mut command = Command::new("claude");
    let interactive = options.task.trim().is_empty();
    if !interactive {
        // The prompt goes first: --allowedTools and --mcp-config take several values.
        command
            .arg(format!("{}\n\n{}", snapshot(ctx), options.task))
            .arg("-p");
    }
    command.arg("--append-system-prompt").arg(AGENT_PROMPT);
    if let Some(model) = &options.model {
        command.arg("--model").arg(model);
    }
    if options.read_only {
        // Hiding stackpaca's exec tools is not enough: Claude Code's own Bash could still
        // run provider CLIs, and other MCP servers may change resources. Keep only local
        // file reading, only the stackpaca server, and deny anything not pre-approved.
        command
            .arg("--tools")
            .arg(READ_ONLY_BUILTINS)
            .arg("--strict-mcp-config")
            .arg("--permission-mode")
            .arg("dontAsk");
    }
    command
        .arg("--allowedTools")
        .arg(allowed.join(","))
        .arg("--mcp-config")
        .arg(config.to_string());
    let status = command
        .status()
        .map_err(|e| format!("Could not start claude: {e}"))?;
    Ok(runner::exit_code(status.code()))
}

struct Client {
    agent: ureq::Agent,
    base: String,
    auth: (String, String),
}

impl Client {
    fn new() -> Result<Client, String> {
        let auth = if let Some(key) = env::var("ANTHROPIC_API_KEY").ok().filter(|k| !k.is_empty()) {
            ("x-api-key".to_string(), key)
        } else if let Some(token) = env::var("ANTHROPIC_AUTH_TOKEN")
            .ok()
            .filter(|k| !k.is_empty())
        {
            ("authorization".to_string(), format!("Bearer {token}"))
        } else if runner::which("ant").is_some() {
            // Use the active `ant auth login` profile without storing anything.
            let out = runner::capture(
                "ant",
                &["auth", "print-credentials", "--access-token"],
                &[],
                Duration::from_secs(30),
            );
            let token = out.stdout.trim().to_string();
            if out.status != runner::RunStatus::Ok || token.is_empty() {
                return Err(
                    "No Anthropic credentials: set ANTHROPIC_API_KEY or run `ant auth login`."
                        .into(),
                );
            }
            ("authorization".to_string(), format!("Bearer {token}"))
        } else {
            return Err("No Anthropic credentials: set ANTHROPIC_API_KEY, run `ant auth login`, or use --engine claude-code.".into());
        };
        let base = env::var("ANTHROPIC_BASE_URL")
            .ok()
            .filter(|b| !b.is_empty())
            .unwrap_or_else(|| "https://api.anthropic.com".into());
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(600)))
            .http_status_as_error(false)
            .build()
            .into();
        Ok(Client { agent, base, auth })
    }

    fn messages(&self, body: &Value, beta: Option<&str>) -> Result<Value, String> {
        let url = format!("{}/v1/messages", self.base.trim_end_matches('/'));
        let mut delay = 2;
        for attempt in 0..5 {
            let mut request = self
                .agent
                .post(&url)
                .header("content-type", "application/json")
                .header("anthropic-version", API_VERSION)
                .header(&self.auth.0, &self.auth.1);
            if let Some(beta) = beta {
                request = request.header("anthropic-beta", beta);
            }
            match request.send_json(body) {
                Ok(mut response) => {
                    let status = response.status().as_u16();
                    let retry_after = response
                        .headers()
                        .get("retry-after")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|v| v.parse::<u64>().ok());
                    let value: Value = response.body_mut().read_json().unwrap_or_else(
                        |e| json!({"error": {"message": format!("Unreadable response: {e}")}}),
                    );
                    if (200..300).contains(&status) {
                        return Ok(value);
                    }
                    let message = value["error"]["message"]
                        .as_str()
                        .unwrap_or("request failed")
                        .to_string();
                    let retryable = matches!(status, 408 | 409 | 429 | 500 | 502 | 503 | 504 | 529);
                    if !retryable || attempt == 4 {
                        return Err(format!("Claude API error {status}: {message}"));
                    }
                    let wait = retry_after.unwrap_or(delay).min(60);
                    eprintln!("  (API {status}, retrying in {wait}s)");
                    thread::sleep(Duration::from_secs(wait));
                }
                Err(e) if attempt < 4 => {
                    eprintln!("  (network error: {e}; retrying in {delay}s)");
                    thread::sleep(Duration::from_secs(delay));
                }
                Err(e) => return Err(format!("Cannot reach the Claude API: {e}")),
            }
            delay = (delay * 2).min(30);
        }
        Err("Claude API request failed".into())
    }
}

/// Models that accept server-side refusal fallbacks with `fallbacks: "default"`.
fn supports_fallbacks(model: &str) -> bool {
    [
        "claude-opus-5-5",
        "claude-opus-5",
        "claude-sonnet-5-5",
        "claude-fable-5-1",
        "claude-fable-5-2",
    ]
    .contains(&model)
}

fn approve(name: &str, input: &Value, yes: bool) -> bool {
    if yes || tools::is_read_only(name) {
        return true;
    }
    let description = match name {
        "run_provider_cli" => {
            let provider = input["provider"].as_str().unwrap_or("?");
            let args: Vec<&str> = input["args"]
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            if crate::redact::unsafe_args(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>()) {
                return false;
            }
            format!("Run {provider:?} with {args:?}")
        }
        "install_cli" => format!(
            "Install the CLI for {}",
            input["provider"].as_str().unwrap_or("?")
        ),
        "set_account_state" => format!(
            "Record {} as {}",
            input["provider"].as_str().unwrap_or("?"),
            input["state"].as_str().unwrap_or("?")
        ),
        "apply_plan" => format!("Apply reviewed plan {}", input["plan"]["digest"]),
        other => format!("{other} {}", short(input)),
    };
    if !io::stdin().is_terminal() {
        eprintln!("  ✗ declined (no terminal to confirm; use --yes to allow): {description}");
        return false;
    }
    eprint!("\n  ? {description}\n    Allow? [y/N] ");
    let _ = io::stderr().flush();
    let mut answer = String::new();
    if io::stdin().lock().read_line(&mut answer).is_err() {
        return false;
    }
    matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

fn short(input: &Value) -> String {
    let mut preview = input.clone();
    if let Some(map) = preview.as_object_mut() {
        map.remove("args");
        map.remove("plan");
        map.remove("workload");
    }
    crate::redact::value(&mut preview);
    let text = preview.to_string();
    if text.chars().count() > 160 {
        format!("{}…", text.chars().take(160).collect::<String>())
    } else {
        text
    }
}

fn read_follow_up() -> Option<String> {
    if !io::stdin().is_terminal() {
        return None;
    }
    eprint!("\n› ");
    let _ = io::stderr().flush();
    let mut line = String::new();
    match io::stdin().lock().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => {
            let line = line.trim().to_string();
            (!line.is_empty() && !matches!(line.as_str(), "exit" | "quit" | "q")).then_some(line)
        }
    }
}

fn run_api(mut ctx: Ctx, options: Options) -> Result<ExitCode, String> {
    let client = Client::new()?;
    let model = options
        .model
        .clone()
        .unwrap_or_else(|| DEFAULT_MODEL.to_string());
    let access = tools::Access::for_agent(options.read_only);
    let tool_defs: Vec<Value> = tools::definitions(access)
        .into_iter()
        .map(|t| json!({"name": t.name, "description": t.description, "input_schema": t.schema}))
        .collect();
    let system = format!("{AGENT_PROMPT}\n{}", access.instructions());
    let beta = supports_fallbacks(&model).then_some(FALLBACK_BETA);
    let mut messages: Vec<Value> = Vec::new();
    let mut task = options.task.trim().to_string();
    if task.is_empty() {
        eprintln!("stackpaca agent ({model}). Describe what you need; empty line to exit.");
        task = read_follow_up().ok_or("No task given. Usage: stackpaca agent \"<task>\"")?;
    }
    messages
        .push(json!({"role": "user", "content": format!("{}\n\nTask: {}", snapshot(&ctx), task)}));
    let (mut input_tokens, mut output_tokens, mut cached_tokens) = (0u64, 0u64, 0u64);
    let mut code = ExitCode::SUCCESS;
    'conversation: loop {
        let mut turns = 0;
        loop {
            turns += 1;
            if turns > options.max_turns {
                eprintln!(
                    "\nStopped after {} model turns (--max-turns).",
                    options.max_turns
                );
                code = ExitCode::from(2);
                break;
            }
            let mut body = json!({
                "model": model,
                "max_tokens": MAX_TOKENS,
                "system": system,
                "tools": tool_defs,
                "messages": messages,
                "output_config": {"effort": options.effort},
                "cache_control": {"type": "ephemeral"},
            });
            if beta.is_some() {
                body["fallbacks"] = json!("default");
            }
            let response = client.messages(&body, beta)?;
            let usage = &response["usage"];
            input_tokens += usage["input_tokens"].as_u64().unwrap_or(0);
            output_tokens += usage["output_tokens"].as_u64().unwrap_or(0);
            cached_tokens += usage["cache_read_input_tokens"].as_u64().unwrap_or(0);
            let content = response["content"].as_array().cloned().unwrap_or_default();
            let stop = response["stop_reason"].as_str().unwrap_or("");
            // Append the full content unchanged (including thinking blocks) before acting.
            messages.push(json!({"role": "assistant", "content": content}));
            for block in &content {
                match block["type"].as_str() {
                    Some("text") => {
                        let text = block["text"].as_str().unwrap_or("");
                        if !text.trim().is_empty() {
                            println!("{}", text.trim_end());
                        }
                    }
                    Some("fallback") => eprintln!(
                        "  (served by fallback model {})",
                        block["to"]["model"].as_str().unwrap_or("?")
                    ),
                    _ => {}
                }
            }
            match stop {
                "tool_use" => {}
                "refusal" => {
                    let category = response["stop_details"]["category"]
                        .as_str()
                        .unwrap_or("unspecified");
                    eprintln!(
                        "\nClaude declined this request (category: {category}). Rephrase the task or try another model."
                    );
                    code = ExitCode::from(2);
                    break 'conversation;
                }
                "max_tokens" => {
                    eprintln!(
                        "\nThe response hit the output limit; tools in it were not run. Try a narrower task."
                    );
                    code = ExitCode::from(2);
                    break;
                }
                "pause_turn" => continue,
                "model_context_window_exceeded" => {
                    eprintln!(
                        "\nThe conversation exceeded the model's context window. Start a new task."
                    );
                    code = ExitCode::from(2);
                    break 'conversation;
                }
                _ => break,
            }
            let mut results = Vec::new();
            for block in content.iter().filter(|b| b["type"] == "tool_use") {
                let id = block["id"].as_str().unwrap_or_default();
                let name = block["name"].as_str().unwrap_or_default();
                let input = &block["input"];
                eprintln!("  → {name} {}", short(input));
                let (text, is_error) = if approve(name, input, options.yes) {
                    match tools::call(&mut ctx, name, input, access) {
                        Ok(value) => (
                            serde_json::to_string(&value).unwrap_or_default(),
                            tools::failed(&value),
                        ),
                        Err(message) => (message, true),
                    }
                } else {
                    ("The user declined this action. Do not retry it; ask what they would like instead.".to_string(), true)
                };
                eprintln!("    {}", if is_error { "✗ error" } else { "✓ done" });
                let mut result = json!({"type": "tool_result", "tool_use_id": id, "content": text});
                if is_error {
                    result["is_error"] = json!(true);
                }
                results.push(result);
            }
            if results.is_empty() {
                break;
            }
            // All results for one assistant turn go back in a single user message.
            messages.push(json!({"role": "user", "content": results}));
        }
        if options.once {
            break;
        }
        match read_follow_up() {
            Some(next) => messages.push(json!({"role": "user", "content": next})),
            None => break,
        }
    }
    eprintln!(
        "\n(tokens: {input_tokens} input, {cached_tokens} cache-read, {output_tokens} output; model {model})"
    );
    Ok(code)
}

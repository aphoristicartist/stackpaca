mod agent;
mod catalog;
mod config;
mod deploy;
mod hosts;
mod inventory;
mod lifecycle;
mod mcp;
mod money;
mod onboard;
mod planner;
mod redact;
mod runner;
mod setup;
mod skill;
mod systems;
mod tools;

use catalog::{Offer, Provider};
use clap::{Args, CommandFactory, Parser, Subcommand};
use config::{AccountState, OracleAuth, OracleConnection};
use serde_json::json;
use std::{env, ffi::OsString, io::Write, process::ExitCode};
use tools::Ctx;

const AFTER_HELP: &str = "\
Every catalog provider is also a command: `stackpaca <provider> -- <its CLI arguments>`,
e.g. `stackpaca hetzner -- server list -o json` or `stackpaca cloudflare -- d1 list`.

Get started:
  stackpaca init                       install the local skill and read-only MCP
  stackpaca start web postgres auth    combine free services in one setup checklist
  stackpaca guide deploy               publish a new site, API or scheduled job
  stackpaca extend                     discover optional remote agent capabilities

More commands:
  stackpaca find free postgres        rank where a need can be met for free
  stackpaca info neon                 limits, caveats, CLI and setup steps
  stackpaca setup neon --run          install the CLI and log in
  stackpaca status --record           check logins and record working accounts
  stackpaca inventory                 list what already exists (read-only)
  stackpaca guide setup               walk through registration and login
  stackpaca systems list             explore complete system designs and alternatives
  stackpaca systems plan edge-api    check quotas and unknowns for one design
  stackpaca capabilities --json       discover tools, quotas and managed operations
  stackpaca skill --install           install the matching skill for Codex
  stackpaca mcp --read-only           MCP server for Claude Code, Cursor and others";

#[derive(Parser)]
#[command(
    name = "stackpaca",
    version,
    about = env!("CARGO_PKG_DESCRIPTION"),
    long_about = "Stackpaca · Free tiers. Full stack.\n\nFind and combine cloud services, check quotas and deploy through official provider CLIs. Use your existing logins. Each provider controls eligibility and billing.",
    after_help = AFTER_HELP
)]
struct Cli {
    #[command(subcommand)]
    command: Top,
}

#[derive(Subcommand)]
enum Top {
    /// Install the skill and read-only Stackpaca MCP for detected Claude Code and Codex hosts.
    Init(hosts::Init),
    /// Plan registration and CLI setup for a goal, design, or provider. Offline by default.
    Start(onboard::Start),
    /// Create a local static app, HTTP API or scheduled job starter.
    New(deploy::New),
    /// Preview, publish or verify a new Cloudflare Worker. Upload requires reviewed approval.
    Deploy(deploy::Deploy),
    /// Discover optional remote agent tools and register one with explicit consent.
    Extend(hosts::Extend),
    /// Read one guide from the embedded skill.
    Guide {
        #[arg(help = format!("Choose {}. Omit for the index.", skill::topics().join(", ")))]
        topic: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Discover and combine system designs. Offline only.
    Systems {
        #[arg(long, global = true)]
        json: bool,
        #[command(subcommand)]
        action: Option<systems::Command>,
    },
    /// Machine-readable operations, metering and adapter coverage.
    Capabilities {
        #[arg(long)]
        provider: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Show catalog limits or live AWS usage, scoped Neon branch or D1 database counts.
    Usage {
        #[arg(long)]
        provider: String,
        #[arg(long)]
        live: bool,
        #[arg(long, requires = "live")]
        scope: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Compare a workload JSON file offline or prepare a scoped change with --provider.
    Plan {
        #[arg(long,conflicts_with_all=["provider","scope","name","ttl_hours","parent_branch","jurisdiction"],required_unless_present="provider")]
        file: Option<std::path::PathBuf>,
        #[arg(long,requires_all=["scope","name"],value_parser=["cloudflare-d1","neon"])]
        provider: Option<String>,
        #[arg(long)]
        scope: Option<String>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        parent_branch: Option<String>,
        #[arg(long)]
        ttl_hours: Option<u32>,
        #[arg(long)]
        jurisdiction: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Apply one reviewed plan. The digest must exactly match --approve.
    Apply {
        #[arg(long)]
        plan: std::path::PathBuf,
        #[arg(long)]
        approve: String,
        #[arg(long)]
        json: bool,
    },
    /// Check the provider identity of a managed resource.
    Verify {
        operation_id: String,
        #[arg(long)]
        json: bool,
    },
    /// Only prepare a deletion plan. Apply separately after review.
    Destroy {
        operation_id: String,
        #[arg(long, required = true)]
        plan: bool,
        #[arg(long)]
        json: bool,
    },
    /// Read local operation receipts.
    Operation {
        #[command(subcommand)]
        action: OperationAction,
    },
    /// List expired or uncertain resources without deleting anything.
    Cleanup {
        #[arg(long)]
        json: bool,
    },
    /// Print the bundled agent skill for this version.
    Skill {
        /// Install the matching Codex skill. Use init for host setup.
        #[arg(long)]
        install: bool,
        /// Replace differing skill files.
        #[arg(long, requires = "install")]
        force: bool,
    },

    /// List the provider catalog with filters.
    #[command(visible_alias = "catalog")]
    Providers(ListArgs),
    /// Rank providers for a need, e.g. `stackpaca find gpu notebook`.
    Find(FindArgs),
    /// Show everything known about one provider.
    Info {
        provider: String,
        #[arg(long)]
        json: bool,
    },
    /// List category tags with provider counts.
    Categories {
        #[arg(long)]
        json: bool,
    },
    /// Show signup links for providers not recorded as owned.
    Signup {
        provider: Option<String>,
        /// Include providers already recorded as `have`.
        #[arg(long)]
        all: bool,
        /// Open the signup page in your browser (needs one provider).
        #[arg(long)]
        open: bool,
        #[arg(long)]
        category: Option<String>,
    },
    /// Record whether you have an account (does not verify login).
    Account {
        #[command(subcommand)]
        action: AccountAction,
    },
    /// Save non-secret CLI settings for a provider (profiles, regions, contexts).
    Connect(ConnectArgs),
    /// Check local tools: provider CLIs, package managers and agent engines.
    Doctor {
        /// List provider CLIs that are not installed too.
        #[arg(long)]
        all: bool,
        #[arg(long)]
        json: bool,
    },
    /// Check which provider CLIs and API keys are authenticated (read-only).
    Status {
        /// Limit to a provider; repeat for several.
        #[arg(long)]
        provider: Vec<String>,
        /// Check every provider with a check, not only recorded or installed ones.
        #[arg(long)]
        all: bool,
        #[arg(long)]
        json: bool,
        /// Maximum seconds per check.
        #[arg(long, default_value_t = 20, value_parser = clap::value_parser!(u64).range(1..=120))]
        timeout: u64,
        /// Record providers that pass as `have`.
        #[arg(long)]
        record: bool,
    },
    /// Show, or with --run perform, the install, login and verify steps for a provider.
    Setup {
        provider: String,
        /// Install the CLI if missing, run its interactive login, verify, and record the account.
        #[arg(long, conflicts_with = "json")]
        run: bool,
        #[arg(long)]
        json: bool,
    },
    /// Run a provider's interactive login command.
    Login { provider: String },
    /// Query authenticated providers and return a machine-readable resource inventory.
    Inventory {
        /// Limit to a provider; repeat for several.
        #[arg(long)]
        provider: Vec<String>,
        /// Query every provider with inventory queries.
        #[arg(long)]
        all: bool,
        /// Output structured JSON for agents and scripts.
        #[arg(long)]
        json: bool,
        /// Maximum seconds per provider query.
        #[arg(long, default_value_t = 20, value_parser = clap::value_parser!(u64).range(1..=120))]
        timeout: u64,
    },
    /// Run a provider's official CLI with its original arguments.
    Exec(Forward),
    /// Common read-only resource and quota queries.
    Inspect {
        #[command(subcommand)]
        target: Inspect,
    },
    /// Estimate a single job's cost; this does not enforce a cloud spend limit.
    Estimate(Estimate),
    /// Run the MCP server on stdio for Claude Code, Cursor and other agents.
    Mcp {
        /// Restrict tools to offline discovery, estimation and workload planning.
        #[arg(long,conflicts_with_all=["read_only","approved_only"])]
        catalog_only: bool,
        /// Disable all write tools, including local state changes.
        #[arg(long)]
        read_only: bool,
        /// Permit only reads and application of the operator-approved plan digest.
        #[arg(long, conflicts_with = "read_only")]
        approved_only: bool,
    },
    /// Ask an AI agent to find, set up and operate resources for you.
    Agent(AgentArgs),
    #[command(external_subcommand)]
    External(Vec<OsString>),
}

#[derive(Args)]
struct ListArgs {
    /// Provider ID. Include the account and all its product entries.
    #[arg(long)]
    provider: Option<String>,
    /// Only entries explicitly marked as requiring no payment card.
    #[arg(long)]
    no_card: bool,
    /// Only entries marked verified against a provider source in the catalog.
    #[arg(long)]
    verified: bool,
    /// Limit to entries checked on a specific date (YYYY-MM-DD).
    #[arg(long)]
    checked_on: Option<String>,
    #[arg(long)]
    category: Option<String>,
    /// Offer type, e.g. always-free, monthly-free, free-plan, cheap-paid.
    #[arg(long)]
    offer: Option<String>,
    /// Only recurring free offers.
    #[arg(long)]
    free: bool,
    /// Only providers not recorded as `have`.
    #[arg(long)]
    missing: bool,
    /// Only providers recorded as `have`.
    #[arg(long)]
    have: bool,
    /// Only providers whose CLI is installed.
    #[arg(long)]
    installed: bool,
    /// Only providers with a CLI adapter.
    #[arg(long)]
    cli: bool,
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct FindArgs {
    /// What you need, e.g. `free postgres`, `gpu`, `s3 storage`, `llm api`.
    #[arg(required_unless_present = "free")]
    words: Vec<String>,
    #[arg(long)]
    category: Option<String>,
    /// Only recurring free offers.
    #[arg(long)]
    free: bool,
    /// Verify logins of configured matches. This issues read-only checks.
    #[arg(long)]
    ready: bool,
    /// Local hint from an account record or installed CLI.
    #[arg(long)]
    configured: bool,
    /// Require an explicitly card-free offer.
    #[arg(long)]
    no_card: bool,
    #[arg(long)]
    verified: bool,
    /// Limit to entries checked on a specific date (YYYY-MM-DD).
    #[arg(long)]
    checked_on: Option<String>,
    #[arg(long)]
    offer: Vec<String>,
    #[arg(long, default_value_t = 15)]
    limit: usize,
    /// Resume a ranked search at the previous response's next_offset.
    #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(u32).range(..=100000))]
    offset: u32,
    #[arg(long)]
    json: bool,
}

#[derive(Subcommand)]
enum AccountAction {
    /// Set an account state locally.
    Set {
        provider: String,
        state: AccountState,
    },
    /// List account states.
    List {
        /// Include providers in `unknown` state.
        #[arg(long)]
        all: bool,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Args)]
struct ConnectArgs {
    provider: String,
    /// Oracle: OCI CLI profile name.
    #[arg(long)]
    profile: Option<String>,
    /// Oracle: authentication method.
    #[arg(long, value_enum)]
    auth: Option<OracleAuth>,
    /// Oracle: region, e.g. us-ashburn-1.
    #[arg(long)]
    region: Option<String>,
    /// Set a non-secret variable for this provider's CLI, e.g. AWS_PROFILE=dev.
    #[arg(long = "set", value_name = "KEY=VALUE")]
    set: Vec<String>,
    /// Remove a saved variable.
    #[arg(long = "unset", value_name = "KEY")]
    unset: Vec<String>,
}

#[derive(Args)]
struct Forward {
    /// Provider id or CLI name.
    provider: String,
    /// Arguments for its installed CLI. Use -- before provider options.
    #[arg(last = true, required = true, value_name = "ARGS")]
    args: Vec<OsString>,
}

#[derive(Subcommand)]
enum Inspect {
    /// Query your Kaggle accelerator quota.
    KaggleQuota,
    /// List Modal apps.
    ModalApps,
    /// List Modal volumes.
    ModalVolumes,
    /// Show Modal workspace billing summary.
    ModalBilling,
    /// Show Cloudflare account identity using Wrangler.
    CloudflareIdentity,
    /// List Cloudflare D1 databases.
    CloudflareD1,
    /// List Cloudflare R2 buckets.
    CloudflareR2,
    /// List Cloudflare Pages projects.
    CloudflarePages,
}

#[derive(Args)]
struct Estimate {
    /// USD per hour.
    #[arg(long,value_parser=money::parse)]
    rate: rust_decimal::Decimal,
    #[arg(long,value_parser=money::parse)]
    hours: rust_decimal::Decimal,
    #[arg(long,default_value="0",value_parser=money::parse)]
    extras: rust_decimal::Decimal,
    /// Omit for no budget check in JSON mode. Text mode retains the $100 comparison.
    #[arg(long,value_parser=money::parse)]
    available: Option<rust_decimal::Decimal>,
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct AgentArgs {
    /// What you want done, in plain language. Omit it to start an interactive session.
    task: Vec<String>,
    /// auto uses the Claude API when ANTHROPIC_API_KEY is set, otherwise Claude Code.
    #[arg(long, default_value = "auto", value_parser = ["auto", "api", "claude-code"])]
    engine: String,
    /// Claude model (default claude-opus-5-5, or STACKPACA_MODEL).
    #[arg(long)]
    model: Option<String>,
    /// Reasoning effort for the API engine.
    #[arg(long, value_parser = ["low", "medium", "high", "xhigh", "max"])]
    effort: Option<String>,
    /// Approve every tool call without asking, including commands that change resources.
    #[arg(long)]
    yes: bool,
    /// Hide the tools that run provider commands or install software. With Claude Code,
    /// also remove its Bash and edit tools and every MCP server except stackpaca.
    #[arg(long)]
    read_only: bool,
    /// Maximum model turns per message (API engine).
    #[arg(long, default_value_t = 40)]
    max_turns: u32,
    /// Exit after the task instead of waiting for follow-up messages.
    #[arg(long)]
    once: bool,
}

type App = Ctx;

fn fit(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        format!("{text:<width$}")
    } else {
        format!("{}…", text.chars().take(width - 1).collect::<String>())
    }
}

fn print_json(value: &serde_json::Value) -> Result<(), String> {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    serde_json::to_writer_pretty(&mut out, value)
        .map_err(|e| format!("Cannot write output: {e}"))?;
    writeln!(out).map_err(|e| format!("Cannot write output: {e}"))
}

fn check_category(category: &Option<String>) -> Result<(), String> {
    if let Some(c) = category
        && !catalog::CATEGORIES.iter().any(|(k, _)| k == c)
    {
        let all: Vec<&str> = catalog::CATEGORIES.iter().map(|(k, _)| *k).collect();
        return Err(format!(
            "Unknown category '{c}'. Categories: {}",
            all.join(", ")
        ));
    }
    Ok(())
}

fn cli_column(p: &Provider) -> String {
    match &p.cli {
        Some(c) if runner::which(&c.bin).is_some() => c.bin.clone(),
        Some(c) => format!("({})", c.bin),
        None if p.api.is_some() => "api".into(),
        None => "-".into(),
    }
}

fn print_table<'a>(app: &App, providers: impl Iterator<Item = &'a Provider>) {
    println!(
        "{:<20} {:<8} {:<14} {:<13} {:<30} NAME",
        "ID", "ACCOUNT", "CLI", "OFFER", "CATEGORIES"
    );
    let mut count = 0;
    for p in providers {
        count += 1;
        println!(
            "{} {:<8} {} {:<13} {} {}",
            fit(&p.id, 20),
            app.state(p).as_str(),
            fit(&cli_column(p), 14),
            p.offer.as_str(),
            fit(&p.categories.join(","), 30),
            p.name
        );
    }
    println!(
        "\n{count} providers. CLI: name = installed, (name) = not installed, api = HTTP API only, - = console only.\nAccount state is a local record, not a login check; run `stackpaca status` to check logins."
    );
}

fn list(app: &App, args: &ListArgs) -> Result<(), String> {
    check_category(&args.category)?;
    let owner = args
        .provider
        .as_deref()
        .map(|id| app.catalog.get(id).map(|p| app.catalog.account_id(p)))
        .transpose()?;
    let offer = match &args.offer {
        Some(o) => Some(Offer::parse(o).ok_or_else(|| {
            let all: Vec<&str> = Offer::ALL.iter().map(|o| o.as_str()).collect();
            format!("Unknown offer '{o}'. Offers: {}", all.join(", "))
        })?),
        None => None,
    };
    if let Some(date) = &args.checked_on {
        planner::validate_checked_on(date)?;
    }
    let selected: Vec<&Provider> = app
        .catalog
        .providers
        .iter()
        .filter(|p| {
            args.category
                .as_ref()
                .is_none_or(|c| p.categories.contains(c))
        })
        .filter(|p| offer.is_none_or(|o| p.offer == o))
        .filter(|p| !args.free || p.offer.is_free())
        .filter(|p| owner.is_none_or(|id| app.catalog.account_id(p) == id))
        .filter(|p| !args.no_card || p.card_required == Some(false))
        .filter(|p| !args.verified || p.confidence.as_deref() == Some("verified"))
        .filter(|p| {
            args.checked_on
                .as_ref()
                .is_none_or(|date| p.verified.as_ref() == Some(date))
        })
        .filter(|p| !args.missing || app.state(p) != AccountState::Have)
        .filter(|p| !args.have || app.state(p) == AccountState::Have)
        .filter(|p| !args.installed || tools::cli_installed(p))
        .filter(|p| !args.cli || p.cli.is_some())
        .collect();
    if args.json {
        let items: Vec<serde_json::Value> = selected
            .iter()
            .map(|p| {
                let mut v = serde_json::to_value(p).unwrap_or_default();
                v["account"] = json!(app.state(p));
                v["cli_installed"] = json!(tools::cli_installed(p));
                v
            })
            .collect();
        return print_json(&json!({"count": items.len(), "providers": items}));
    }
    print_table(app, selected.into_iter());
    Ok(())
}

fn info(app: &App, id: &str, as_json: bool) -> Result<(), String> {
    let p = app.catalog.get(id)?;
    if as_json {
        return print_json(&tools::provider_details(app, p));
    }
    println!("{} ({})", p.name, p.id);
    println!("  Offer:      {}", p.offer);
    println!("  Categories: {}", p.categories.join(", "));
    if let Some(hq) = &p.hq {
        println!("  Based in:   {hq}");
    }
    if let Some(card) = p.card_required {
        println!(
            "  Card:       {}",
            if card { "required" } else { "not required" }
        );
    }
    println!("  Account:    {} (local record)", app.state(p));
    if let Some(parent) = &p.parent {
        println!("  Account of: {parent}");
    }
    if !p.free_tier.is_empty() {
        println!("  Free tier:");
        for item in &p.free_tier {
            println!("    - {item}");
        }
    }
    if let Some(price) = &p.price_from {
        println!("  Paid from:  {price}");
    }
    if !p.caveats.is_empty() {
        println!("  Caveats:    {}", p.caveats);
    }
    println!("  Signup:     {}", p.signup);
    if let Some(url) = &p.pricing {
        println!("  Pricing:    {url}");
    }
    if let Some(url) = &p.docs {
        println!("  Docs:       {url}");
    }
    if let Some(rclone) = &p.rclone {
        println!("  rclone:     backend `{rclone}` (rclone config create <name> {rclone} ...)");
    }
    if let Some(api) = &p.api {
        println!(
            "  API:        {}{}{}",
            api.base_url,
            if api.openai_compatible {
                " (OpenAI-compatible)"
            } else {
                ""
            },
            api.key_env
                .as_ref()
                .map(|k| format!(", key in ${k}"))
                .unwrap_or_default()
        );
    }
    if let Some(cli) = &p.cli {
        println!(
            "  CLI:        {} ({})",
            cli.bin,
            if runner::which(&cli.bin).is_some() {
                "installed"
            } else {
                "not installed"
            }
        );
        if !cli.inventory.is_empty() {
            let resources: Vec<&str> = cli.inventory.iter().map(|q| q.resource.as_str()).collect();
            println!("  Inventory:  {}", resources.join(", "));
        }
        println!(
            "  Run:        stackpaca {} -- <{} arguments>",
            p.id, cli.bin
        );
    }
    if let Some(verified) = &p.verified {
        println!(
            "  Checked:    {verified}{}",
            p.confidence
                .as_ref()
                .map(|c| format!(" ({c})"))
                .unwrap_or_default()
        );
    }
    println!();
    setup::print(&setup::plan(app.catalog.setup_provider(p)));
    Ok(())
}

fn find(app: &App, args: &FindArgs) -> Result<(), String> {
    check_category(&args.category)?;
    let mut input = json!({
        "query": args.words.join(" "),
        "free_only": args.free,
        "ready_only": args.ready,"configured_only":args.configured,"no_card":args.no_card,
        "verified_only":args.verified,"offer":args.offer,"checked_on":args.checked_on,
        "limit": args.limit.clamp(1, 100), "offset":args.offset,
    });
    if let Some(c) = &args.category {
        input["category"] = json!(c);
    }
    let result = tools::search(app, &input)?;
    if args.json {
        return print_json(&result);
    }
    let results = result["results"].as_array().cloned().unwrap_or_default();
    if results.is_empty() {
        if result["total"] == 0 {
            println!("No matches. Try other words, or `stackpaca categories`.");
        } else {
            println!("End of results. Omit --offset to start again.");
        }
        return Ok(());
    }
    for r in &results {
        let ready = match (r["account"].as_str(), r["cli_installed"].as_bool()) {
            (Some("have"), Some(true)) => " [account, CLI installed]",
            (Some("have"), _) => " [account]",
            (_, Some(true)) => " [CLI installed]",
            _ => "",
        };
        println!(
            "{} — {} ({}){}",
            r["id"].as_str().unwrap_or(""),
            r["name"].as_str().unwrap_or(""),
            r["offer"].as_str().unwrap_or(""),
            ready
        );
        let free: Vec<&str> = r["free_tier"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str()).take(3).collect())
            .unwrap_or_default();
        if !free.is_empty() {
            println!("    free: {}", free.join("; "));
        } else if let Some(price) = r["price_from"].as_str() {
            println!("    from: {price}");
        }
        if let Some(caveats) = r["caveats"].as_str().filter(|c| !c.is_empty()) {
            println!("    note: {}", runner::first_line(caveats, 160));
        }
    }
    if let Some(next) = result["next_offset"].as_u64() {
        println!("\nContinue this search with --offset {next}.");
    }
    println!("\n`stackpaca info <id>` for details and setup steps.");
    Ok(())
}

fn signup(
    app: &App,
    id: Option<String>,
    all: bool,
    open: bool,
    category: Option<String>,
) -> Result<ExitCode, String> {
    check_category(&category)?;
    if open && id.is_none() {
        return Err(
            "Specify one provider with --open; use `stackpaca signup` to list links.".into(),
        );
    }
    if let Some(id) = id {
        let p = app.catalog.get(&id)?;
        println!(
            "{} [{}]\nSignup/console: {}\nDocs: {}\n{}",
            p.name,
            app.state(p),
            p.signup,
            p.docs.as_deref().or(p.pricing.as_deref()).unwrap_or("-"),
            if p.caveats.is_empty() {
                p.free_tier.join("; ")
            } else {
                p.caveats.clone()
            }
        );
        if open {
            return runner::open_url(&p.signup);
        }
        return Ok(ExitCode::SUCCESS);
    }
    println!("Signup and console links (unknown does not mean you lack an account):\n");
    for p in &app.catalog.providers {
        // Local tools and product entries of a parent account need no separate signup.
        if p.offer == Offer::LocalTool || p.parent.is_some() {
            continue;
        }
        if category.as_ref().is_some_and(|c| !p.categories.contains(c)) {
            continue;
        }
        if !all && app.state(p) == AccountState::Have {
            continue;
        }
        let summary = p
            .free_tier
            .first()
            .cloned()
            .unwrap_or_else(|| p.caveats.clone());
        println!(
            "{} {:<8} {} {}\n                     {}",
            fit(&p.id, 20),
            app.state(p).as_str(),
            fit(&p.name, 26),
            p.signup,
            runner::first_line(&summary, 110)
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn connect(app: &mut App, args: ConnectArgs) -> Result<(), String> {
    let p = app.catalog.get(&args.provider)?;
    let id = app.catalog.account_id(p).to_string();
    let oracle_flags = args.profile.is_some() || args.auth.is_some() || args.region.is_some();
    if id == "oracle" && (oracle_flags || (args.set.is_empty() && args.unset.is_empty())) {
        let profile = args.profile.unwrap_or_else(|| "DEFAULT".into());
        let region = args.region.unwrap_or_else(|| "us-ashburn-1".into());
        if profile.trim().is_empty() || region.trim().is_empty() {
            return Err("Oracle profile and region must not be empty".into());
        }
        app.update(|c| {
            c.oracle = Some(OracleConnection {
                profile: profile.clone(),
                auth: args.auth.unwrap_or(OracleAuth::SecurityToken),
                region: region.clone(),
            });
        })?;
        println!(
            "Oracle connection saved: profile {profile}, region {region}; secrets remain in OCI's configuration."
        );
        return Ok(());
    }
    if oracle_flags {
        return Err("--profile, --auth and --region apply to oracle; use --set KEY=VALUE for other providers".into());
    }
    if args.set.is_empty() && args.unset.is_empty() {
        let vars = app.config.env.get(&id).cloned().unwrap_or_default();
        if vars.is_empty() {
            println!(
                "No saved settings for {id}. Example: stackpaca connect {id} --set PROFILE_VAR=value"
            );
        }
        for (k, v) in vars {
            println!("{k}={v}");
        }
        return Ok(());
    }
    let mut settings = std::collections::BTreeMap::new();
    for pair in &args.set {
        let (key, value) = pair
            .split_once('=')
            .ok_or_else(|| format!("Expected KEY=VALUE, got '{pair}'"))?;
        let key = key.trim();
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!("Invalid variable name '{key}'"));
        }
        if config::looks_secret(key) {
            return Err(format!(
                "'{key}' looks like a credential. stackpaca does not store secrets; use the provider CLI's own login or your secret manager."
            ));
        }
        settings.insert(key.to_string(), value.to_string());
    }
    app.update(|c| {
        let entry = c.env.entry(id.clone()).or_default();
        entry.extend(settings);
        for key in &args.unset {
            entry.remove(key);
        }
        if entry.is_empty() {
            c.env.remove(&id);
        }
    })?;
    println!("Saved settings for {id} in {}", app.config_path.display());
    Ok(())
}

fn doctor(app: &App, all: bool, as_json: bool) -> Result<(), String> {
    let mut bins: Vec<(String, Vec<String>)> = Vec::new();
    for p in &app.catalog.providers {
        if let Some(cli) = &p.cli {
            match bins.iter_mut().find(|(b, _)| *b == cli.bin) {
                Some((_, ids)) => ids.push(p.id.clone()),
                None => bins.push((cli.bin.clone(), vec![p.id.clone()])),
            }
        }
    }
    bins.sort();
    let tools_list = [
        "brew", "uv", "pipx", "python3", "npm", "cargo", "go", "curl", "rclone", "sky", "claude",
        "ant", "codex",
    ];
    let engines = json!({
        "anthropic_api_key": env::var_os("ANTHROPIC_API_KEY").is_some() || env::var_os("ANTHROPIC_AUTH_TOKEN").is_some(),
        "claude_code": runner::which("claude").is_some(),
        "ant_cli": runner::which("ant").is_some(),
    });
    if as_json {
        let clis: Vec<serde_json::Value> = bins
            .iter()
            .map(|(b, ids)| json!({"bin": b, "installed": runner::which(b).map(|p| p.display().to_string()), "providers": ids}))
            .collect();
        let local: serde_json::Map<String, serde_json::Value> = tools_list
            .iter()
            .map(|t| (t.to_string(), json!(runner::which(t).is_some())))
            .collect();
        return print_json(&json!({
            "config": app.config_path.display().to_string(),
            "catalog_providers": app.catalog.providers.len(),
            "user_provider_files": app.catalog.user_files,
            "clis": clis,
            "local_tools": local,
            "agent_engines": engines,
        }));
    }
    println!("Provider CLIs (installed means on PATH, not logged in; see `stackpaca status`):");
    let mut installed = 0;
    for (bin, ids) in &bins {
        let found = runner::which(bin).is_some();
        installed += found as usize;
        if found || all {
            println!(
                "  {} {:<13} {}",
                fit(bin, 14),
                if found { "installed" } else { "-" },
                fit(&ids.join(", "), 60)
            );
        }
    }
    println!(
        "\n{installed} of {} known CLIs installed.{}",
        bins.len(),
        if all {
            ""
        } else {
            " Use `--all` to list the others and `stackpaca setup <id>` to preview installation."
        }
    );
    let present: Vec<&str> = tools_list
        .iter()
        .copied()
        .filter(|t| runner::which(t).is_some())
        .collect();
    println!("Local tools: {}", present.join(", "));
    println!(
        "Agent engines: API key {}, Claude Code {}, ant CLI {}",
        if engines["anthropic_api_key"] == true {
            "set"
        } else {
            "not set"
        },
        if engines["claude_code"] == true {
            "installed"
        } else {
            "not installed"
        },
        if engines["ant_cli"] == true {
            "installed"
        } else {
            "not installed"
        }
    );
    println!(
        "Config: {}\nCatalog: {} providers{}",
        app.config_path.display(),
        app.catalog.providers.len(),
        if app.catalog.user_files.is_empty() {
            String::new()
        } else {
            format!(" (user files: {})", app.catalog.user_files.join(", "))
        }
    );
    Ok(())
}

fn status(
    app: &mut App,
    ids: &[String],
    all: bool,
    as_json: bool,
    timeout: u64,
    record: bool,
) -> Result<(), String> {
    let results = inventory::status(&app.catalog, &app.config, ids, all, timeout)?;
    let mut recorded = Vec::new();
    if record {
        for r in results.iter().filter(|r| r.auth == "ok") {
            let p = app.catalog.get(&r.provider)?;
            let id = app.catalog.account_id(p).to_string();
            if app.config.accounts.get(&id) != Some(&AccountState::Have) && !recorded.contains(&id)
            {
                recorded.push(id);
            }
        }
        if !recorded.is_empty() {
            app.update(|c| {
                for id in &recorded {
                    c.accounts.insert(id.clone(), AccountState::Have);
                }
            })?;
        }
    }
    if as_json {
        return print_json(&json!({"results": results, "recorded": recorded}));
    }
    println!(
        "{:<20} {:<8} {:<14} {:<14} DETAIL",
        "PROVIDER", "ACCOUNT", "VIA", "AUTH"
    );
    for r in &results {
        println!(
            "{} {:<8} {} {:<14} {}",
            fit(&r.provider, 20),
            r.account.as_str(),
            fit(&r.via, 14),
            r.auth,
            r.detail
                .as_deref()
                .map(|d| runner::first_line(d, 70))
                .unwrap_or_default()
        );
    }
    let ok = results.iter().filter(|r| r.auth == "ok").count();
    println!("\n{ok} of {} checks passed.", results.len());
    let failed: Vec<&str> = results
        .iter()
        .filter(|r| r.auth == "failed" || r.auth == "timeout")
        .map(|r| r.provider.as_str())
        .collect();
    if !failed.is_empty() {
        println!(
            "Log in again with `stackpaca login <id>` (or `stackpaca setup <id> --run`): {}",
            failed.join(", ")
        );
    }
    if !recorded.is_empty() {
        println!("Recorded as have: {}", recorded.join(", "));
    } else if !record && ok > 0 {
        println!("`--record` saves passing providers as `have`; `--all` checks every provider.");
    }
    Ok(())
}

fn setup_cmd(app: &mut App, id: &str, run: bool, as_json: bool) -> Result<ExitCode, String> {
    let requested = app.catalog.get(id)?;
    let p = app.catalog.setup_provider(requested).clone();
    if run && (!app.catalog.trusted(requested) || !app.catalog.trusted(&p)) {
        return Err(
            "Review and explicitly trust this local extension before running setup.".into(),
        );
    }
    let plan = setup::plan(&p);
    if as_json {
        print_json(&json!(plan))?;
        return Ok(ExitCode::SUCCESS);
    }
    setup::print(&plan);
    if !run {
        println!(
            "\nRun `stackpaca setup {} --run` to perform these steps.",
            p.id
        );
        return Ok(ExitCode::SUCCESS);
    }
    let Some(cli) = &p.cli else {
        println!("\nOpening the console; this provider has no CLI adapter.");
        return runner::open_url(&p.signup);
    };
    if !plan.installed {
        let command = plan
            .install
            .clone()
            .ok_or("No supported installer is available on this machine.")?;
        println!("\n$ {}", command.join(" "));
        let code = runner::interactive(&command[0], &command[1..], &[])?;
        if code != ExitCode::SUCCESS {
            eprintln!("Installer failed. Check the package and PATH before attempting login.");
            return Ok(code);
        }
        if runner::which(&cli.bin).is_none() {
            eprintln!(
                "{} is still not on PATH after installation; check the installer output and your PATH.",
                cli.bin
            );
            return Ok(ExitCode::FAILURE);
        }
    }
    let vars = app.config.provider_env(&app.catalog, &p);
    if let Some(login) = &plan.login {
        println!("\n$ {}", login.join(" "));
        let code = runner::interactive(&login[0], &login[1..], &vars)?;
        if code != ExitCode::SUCCESS {
            eprintln!("Login did not succeed.");
            return Ok(code);
        }
    }
    if let Some(verify) = &plan.verify {
        println!("\nVerifying with `{}` …", verify.join(" "));
        let results = inventory::status(
            &app.catalog,
            &app.config,
            std::slice::from_ref(&p.id),
            true,
            60,
        )?;
        let ok = results.iter().any(|r| r.auth == "ok");
        if ok {
            let id = app.catalog.account_id(&p).to_string();
            app.update(|c| {
                c.accounts.insert(id.clone(), AccountState::Have);
            })?;
            println!("Authenticated. Recorded {id} as have.");
        } else {
            let detail = results
                .first()
                .and_then(|r| r.detail.clone())
                .unwrap_or_default();
            println!("Verification failed: {detail}");
            return Ok(ExitCode::from(2));
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn login(app: &App, id: &str) -> Result<ExitCode, String> {
    let requested = app.catalog.get(id)?;
    let p = app
        .catalog
        .auth_provider(requested)
        .filter(|a| a.cli.is_some())
        .unwrap_or(requested);
    if !app.catalog.trusted(requested) || !app.catalog.trusted(p) {
        return Err("Review and explicitly trust this local extension before login.".into());
    }
    let cli = p
        .cli
        .as_ref()
        .ok_or_else(|| format!("{} has no CLI; sign in at {}", p.name, p.signup))?;
    if cli.login.is_empty() {
        return Err(format!(
            "No login command is catalogued for {}; see {}",
            p.name,
            p.docs.as_deref().unwrap_or(&p.signup)
        ));
    }
    if runner::which(&cli.bin).is_none() {
        return Err(format!(
            "'{}' is not installed. Run `stackpaca setup {}`.",
            cli.bin, p.id
        ));
    }
    let vars = app.config.provider_env(&app.catalog, p);
    runner::interactive(&cli.bin, &cli.login, &vars)
}

fn inventory_cmd(
    app: &App,
    ids: &[String],
    all: bool,
    as_json: bool,
    timeout: u64,
) -> Result<ExitCode, String> {
    let report = inventory::report(&app.catalog, &app.config, ids, all, timeout)?;
    let complete = report["complete"].as_bool().unwrap_or(false);
    if as_json {
        print_json(&report)?;
    } else {
        let results = report["results"].as_array().cloned().unwrap_or_default();
        for e in &results {
            let count = match &e["data"] {
                serde_json::Value::Array(items) => format!(" ({} items)", items.len()),
                _ => String::new(),
            };
            println!(
                "{} {} {}{}{}",
                fit(e["provider"].as_str().unwrap_or(""), 14),
                fit(e["resource"].as_str().unwrap_or(""), 32),
                e["status"].as_str().unwrap_or(""),
                count,
                if e["truncated"] == true {
                    " (truncated)"
                } else {
                    ""
                }
            );
            if let Some(error) = e["error"].as_str() {
                eprintln!(
                    "  {}: {}",
                    e["provider"].as_str().unwrap_or(""),
                    runner::first_line(error, 160)
                );
            }
        }
        if results.is_empty() {
            println!("No providers selected. Record accounts or install CLIs, or use --all.");
        }
        println!("\nUse --json for resource data; this is a partial, read-only inventory.");
    }
    Ok(if complete {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}

/// Pass arguments directly to a provider's CLI, interactively.
fn run_provider(app: &App, id: &str, args: &[OsString]) -> Result<ExitCode, String> {
    let p = app.catalog.get(id)?;
    if !app.catalog.trusted(p) {
        return Err(format!(
            "Review the local provider {id} before opting in with STACKPACA_TRUST_EXTENSIONS=1."
        ));
    }
    let cli = p.cli.as_ref().ok_or_else(|| {
        format!(
            "{} has no configured CLI adapter. Use {} for its console; docs: {}",
            p.name,
            p.signup,
            p.docs.as_deref().unwrap_or("-")
        )
    })?;
    if runner::which(&cli.bin).is_none() {
        return Err(format!(
            "'{}' is not installed or not on PATH. Run `stackpaca setup {}`; documentation: {}",
            cli.bin,
            p.id,
            p.docs.as_deref().unwrap_or(&p.signup)
        ));
    }
    let vars = app.config.provider_env(&app.catalog, p);
    // No shell: each argument is passed exactly, including spaces and metacharacters.
    runner::interactive(&cli.bin, args, &vars)
}

fn estimate(e: Estimate) -> Result<ExitCode, String> {
    let available = e.available.or_else(|| (!e.json).then(|| 100.into()));
    let result = money::estimate(e.rate, e.hours, e.extras, available)?;
    let over = result["over_budget"] == true;
    if e.json {
        print_json(&result)?;
    } else {
        for key in ["compute", "extras", "total", "available", "remaining"] {
            println!("{}: ${:.2}", key, result[key].as_f64().unwrap_or_default());
        }
        if e.available.is_none() {
            println!("Using a default $100 comparison, unrelated to your account balance.");
        }
        if over {
            println!("OVER the specified available amount.");
        }
        println!("{}", result["note"].as_str().unwrap_or_default());
    }
    Ok(if over {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    })
}

#[derive(Subcommand)]
enum OperationAction {
    Get {
        operation_id: String,
        #[arg(long)]
        json: bool,
    },
    List {
        #[arg(long)]
        json: bool,
    },
}
fn emit(value: serde_json::Value) -> Result<ExitCode, String> {
    print_json(&value)?;
    Ok(
        if tools::failed(&value) || value["decision"] == "blocked" || value["complete"] == false {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        },
    )
}
fn read_json(path: &std::path::Path) -> Result<serde_json::Value, String> {
    use std::io::Read;
    let input: Box<dyn Read> = if path == std::path::Path::new("-") {
        Box::new(std::io::stdin())
    } else {
        Box::new(std::fs::File::open(path).map_err(|e| e.to_string())?)
    };
    let mut buf = Vec::new();
    input
        .take(1024 * 1024 + 1)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() > 1024 * 1024 {
        return Err("JSON file exceeds 1 MiB".into());
    }
    serde_json::from_slice(&buf)
        .map_err(|e| format!("Invalid JSON at line {} column {}", e.line(), e.column()))
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    if let Top::Skill { install, force } = cli.command {
        return skill::show_or_install(install, force).map(|_| ExitCode::SUCCESS);
    }
    match &cli.command {
        Top::Init(o) => return guided(hosts::init(o)?, o.json),
        Top::Guide { topic, json } => return guided(skill::guide(topic.as_deref())?, *json),
        Top::New(o) => return guided(deploy::new_project(o)?, o.json),
        _ => {}
    }
    let mut app = Ctx::load()?;
    match cli.command {
        Top::Init(_) | Top::Guide { .. } | Top::New(_) => unreachable!(),
        Top::Start(o) => {
            return guided(onboard::start(&app, &o)?, o.json);
        }
        Top::Deploy(o) => return guided(deploy::deploy(&app, &o)?, o.json),
        Top::Extend(o) => return guided(hosts::extend(&app, &o)?, o.json),
        Top::Systems { action, json } => return systems::run(&mut app, action, json),
        Top::Capabilities { provider, .. } => {
            return emit(planner::capabilities(
                &app,
                provider.as_deref(),
                tools::Access::Full,
            )?);
        }
        Top::Usage {
            provider,
            live,
            scope,
            ..
        } => return emit(planner::usage(&app, &provider, live, scope.as_deref())?),
        Top::Plan {
            file,
            provider,
            name,
            scope,
            parent_branch,
            ttl_hours,
            jurisdiction,
            ..
        } => {
            if let Some(path) = file {
                return emit(planner::plan(&app, &read_json(&path)?)?);
            }
            let mut target = json!({"provider":provider,"name":name,"scope":scope,"parent_branch":parent_branch,"ttl_hours":ttl_hours,"jurisdiction":jurisdiction});
            if let Some(m) = target.as_object_mut() {
                m.retain(|_, v| !v.is_null())
            }
            return emit(lifecycle::create_plan(&app, &target)?);
        }
        Top::Apply { plan, approve, .. } => {
            return emit(lifecycle::apply(&app, &read_json(&plan)?, &approve)?);
        }
        Top::Verify { operation_id, .. } => return emit(lifecycle::verify(&app, &operation_id)?),
        Top::Destroy { operation_id, .. } => {
            return emit(lifecycle::teardown(&app, &operation_id)?);
        }
        Top::Operation { action } => {
            return emit(match action {
                OperationAction::Get { operation_id, .. } => {
                    lifecycle::operations(&app, Some(&operation_id), false)?
                }
                OperationAction::List { .. } => lifecycle::operations(&app, None, false)?,
            });
        }
        Top::Cleanup { .. } => return emit(lifecycle::operations(&app, None, true)?),
        Top::Skill { .. } => unreachable!(),

        Top::Providers(args) => list(&app, &args)?,
        Top::Find(args) => find(&app, &args)?,
        Top::Info { provider, json } => info(&app, &provider, json)?,
        Top::Categories { json: as_json } => {
            let value = tools::categories(&app);
            if as_json {
                print_json(&value)?;
            } else {
                for c in value["categories"].as_array().into_iter().flatten() {
                    println!(
                        "{:<16} {:>4}  {}",
                        c["category"].as_str().unwrap_or(""),
                        c["providers"],
                        c["description"].as_str().unwrap_or("")
                    );
                }
            }
        }
        Top::Signup {
            provider,
            all,
            open,
            category,
        } => return signup(&app, provider, all, open, category),
        Top::Account { action } => match action {
            AccountAction::Set { provider, state } => {
                let p = app.catalog.get(&provider)?;
                let id = app.catalog.account_id(p).to_string();
                let name = app
                    .catalog
                    .find(&id)
                    .map(|p| p.name.clone())
                    .unwrap_or_default();
                app.update(|c| {
                    c.accounts.insert(id, state);
                })?;
                println!(
                    "{name}: {state} (recorded locally in {})",
                    app.config_path.display()
                );
            }
            AccountAction::List { all, json: as_json } => {
                let rows: Vec<(&Provider, AccountState)> = app
                    .catalog
                    .providers
                    .iter()
                    .filter(|p| p.parent.is_none())
                    .map(|p| (p, app.state(p)))
                    .filter(|(_, s)| all || *s != AccountState::Unknown)
                    .collect();
                if as_json {
                    let items: Vec<_> = rows
                        .iter()
                        .map(|(p, s)| json!({"provider": p.id, "name": p.name, "state": s}))
                        .collect();
                    print_json(&json!({"accounts": items}))?;
                } else {
                    for (p, s) in &rows {
                        println!("{} {:<9} {}", fit(&p.id, 20), s.as_str(), p.name);
                    }
                    if !all {
                        println!("\nShowing recorded accounts; --all includes unknown ones.");
                    }
                }
            }
        },
        Top::Connect(args) => connect(&mut app, args)?,
        Top::Doctor { all, json: as_json } => doctor(&app, all, as_json)?,
        Top::Status {
            provider,
            all,
            json: as_json,
            timeout,
            record,
        } => status(&mut app, &provider, all, as_json, timeout, record)?,
        Top::Setup {
            provider,
            run,
            json: as_json,
        } => return setup_cmd(&mut app, &provider, run, as_json),
        Top::Login { provider } => return login(&app, &provider),
        Top::Inventory {
            provider,
            all,
            json: as_json,
            timeout,
        } => {
            return inventory_cmd(&app, &provider, all, as_json, timeout);
        }
        Top::Exec(forward) => return run_provider(&app, &forward.provider, &forward.args),
        Top::Inspect { target } => {
            let (id, args): (&str, &[&str]) = match target {
                Inspect::KaggleQuota => ("kaggle", &["quota"]),
                Inspect::ModalApps => ("modal", &["app", "list"]),
                Inspect::ModalVolumes => ("modal", &["volume", "list"]),
                Inspect::ModalBilling => ("modal", &["billing", "summary"]),
                Inspect::CloudflareIdentity => ("cloudflare", &["whoami"]),
                Inspect::CloudflareD1 => ("cloudflare", &["d1", "list"]),
                Inspect::CloudflareR2 => ("cloudflare", &["r2", "bucket", "list"]),
                Inspect::CloudflarePages => ("cloudflare", &["pages", "project", "list"]),
            };
            let args: Vec<OsString> = args.iter().map(OsString::from).collect();
            return run_provider(&app, id, &args);
        }
        Top::Estimate(e) => return estimate(e),
        Top::Mcp {
            read_only,
            approved_only,
            catalog_only,
        } => {
            let access = if catalog_only {
                tools::Access::CatalogOnly
            } else if approved_only {
                tools::Access::ApprovedOnly
            } else {
                tools::Access::for_agent(read_only)
            };
            mcp::serve(app, access)?;
        }
        Top::Agent(args) => {
            let settings = app.config.agent.clone().unwrap_or_default();
            let model = args
                .model
                .or_else(|| {
                    env::var("STACKPACA_MODEL")
                        .or_else(|_| env::var("FREECLOUD_MODEL"))
                        .ok()
                        .filter(|m| !m.is_empty())
                })
                .or(settings.model);
            let effort = args
                .effort
                .or(settings.effort)
                .unwrap_or_else(|| "high".into());
            let engine = if args.engine == "auto" {
                settings.engine.unwrap_or(args.engine)
            } else {
                args.engine
            };
            let options = agent::Options {
                task: args.task.join(" "),
                engine,
                model,
                effort,
                yes: args.yes,
                read_only: args.read_only,
                max_turns: args.max_turns.max(1),
                once: args.once,
            };
            return agent::run(app, options);
        }
        Top::External(mut words) => {
            let id = words.remove(0);
            let id = id
                .to_str()
                .ok_or("Provider name must be valid UTF-8")?
                .to_string();
            if words.first().is_some_and(|w| w == "--") {
                words.remove(0);
            }
            return run_provider(&app, &id, &words);
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    if env::args_os().len() == 1 {
        println!(
            "Stackpaca {}  ·  Free tiers. Full stack.\n\n  stackpaca providers --free            List recurring free tiers\n  stackpaca providers --free --no-card  Find offers without a payment card\n  stackpaca start provider/neon         See signup and setup steps\n  stackpaca init                        Install the skill and local read-only MCP\n  stackpaca start web postgres auth     Plan a stack and check shared limits\n  stackpaca extend                      Browse optional tools for your agent\n  stackpaca guide                       Read the agent workflow\n  stackpaca --help                      Show all commands",
            env!("CARGO_PKG_VERSION")
        );
        return ExitCode::SUCCESS;
    }
    let requested_json = env::args_os()
        .skip(1)
        .take_while(|arg| arg != "--")
        .any(|arg| arg == "--json");
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) if requested_json && e.use_stderr() => {
            // A parse failure can contain user values. Refer to help without echoing them.
            let mut command = Cli::command();
            command.build();
            let mut sub = &command;
            let mut usage = command.get_name().to_owned();
            for word in env::args_os().skip(1) {
                let Some(next) = word.to_str().and_then(|s| sub.find_subcommand(s)) else {
                    break;
                };
                usage.push(' ');
                usage.push_str(next.get_name());
                sub = next;
            }
            if !sub.get_arguments().any(|a| a.get_long() == Some("json")) {
                e.exit();
            }
            let message = format!("{}. Run {usage} --help for accepted arguments.", e.kind());
            let _ = print_json(
                &json!({"schema_version":1,"status":"failed","error":{"code":"invalid_arguments","message":message}}),
            );
            return ExitCode::from(2);
        }
        Err(e) => e.exit(),
    };
    let machine = requested_json
        && !matches!(
            &cli.command,
            Top::External(_) | Top::Exec(_) | Top::Agent(_)
        );
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            if machine {
                let _ = print_json(
                    &json!({"schema_version":1,"status":"failed","error":{"code":"command_error","message":redact::text(&e)}}),
                );
            } else {
                eprintln!("error: {}", redact::text(&e));
            }
            ExitCode::FAILURE
        }
    }
}

fn guided(v: serde_json::Value, machine: bool) -> Result<ExitCode, String> {
    if machine {
        return emit(v);
    }
    let s = |x: &serde_json::Value| x.as_str().unwrap_or("—").to_owned();
    if let Some(body) = v["markdown"].as_str() {
        print!("{body}")
    }
    if let Some(hosts) = v["hosts"].as_array() {
        for h in hosts {
            println!(
                "{}  {}  ·  skill {}  ·  local MCP {}\n  {}",
                s(&h["host"]),
                s(&h["invoke"]),
                s(&h["skill"]),
                s(&h["mcp"]),
                s(&h["path"])
            );
        }
    }
    if let Some(list) = v["extensions"].as_array() {
        for e in list {
            println!("  {:12} {}", s(&e["id"]), s(&e["purpose"]));
        }
    }
    if v["extension"].is_object() {
        let e = &v["extension"];
        println!(
            "{}\n{}\n{}\n  Account  {}\n  Pricing  {}\n  User registration  {}",
            s(&e["purpose"]),
            s(&e["url"]),
            s(&e["exposure"]),
            s(&v["signup"]),
            s(&v["pricing"]),
            s(&v["registration"])
        );
    }
    if let Some(roles) = v["roles"].as_object() {
        println!(
            "Choose roles  ·  {}",
            roles.keys().cloned().collect::<Vec<_>>().join(", ")
        );
        for example in v["examples"].as_array().unwrap() {
            println!("  {}", s(example));
        }
    }
    if let Some(steps) = v["steps"].as_array() {
        println!("Stackpaca  ·  {}", s(&v["goal"]));
        let c = &v["composition"];
        if c.is_object() {
            println!(
                "{} combinations checked  ·  {} accounts  ·  sample demand {}",
                c["compared"],
                steps.len(),
                s(&c["decision"])
            );
            if c["exhaustive"] == false {
                println!(
                    "  Shortlist from {} eligible combinations. Pin roles to compare particular choices.",
                    c["eligible_combinations"]
                );
            }
            for part in c["roles"].as_array().unwrap() {
                println!(
                    "  {}  →  {}
    {}",
                    s(&part["role"]),
                    s(&part["provider"]),
                    s(&part["check"])
                );
            }
            for rejection in c["rejected"].as_array().unwrap() {
                println!("  Blocked  {}", s(rejection));
            }
            println!("{}", s(&c["assumptions"]));
            if let Some(starter) = c["starter"].as_str() {
                println!(
                    "  Local starter  {starter}
    {}",
                    s(&c["starter_scope"])
                );
            }
            if let Some(other) = c["alternatives"].as_array().and_then(|xs| xs.first()) {
                println!("  Alternative  {}", s(other));
            }
        }
        if let Some(flow) = v["system"]["flow"].as_str() {
            println!("{flow}")
        }
        for p in v["providers"].as_array().unwrap() {
            println!(
                "  {}  ·  {}  ·  {}",
                s(&p["provider"]),
                s(&p["offer"]),
                s(&p["pricing"])
            );
            if let Some(allowance) = p["free_tier"][0].as_str() {
                println!("    {allowance}");
            }
            if let Some(note) = p["caveats"].as_str().filter(|note| !note.is_empty()) {
                println!("    {note}");
            }
        }
        for p in steps {
            println!(
                "\n{}  ·  {}  ·  auth {}",
                s(&p["provider"]),
                s(&p["cli"]),
                s(&p["auth"])
            );
            if p["auth"] == "ok" {
                continue;
            }
            println!("  New account  {}", s(&p["signup"]));
            if !p["installed"].as_bool().unwrap_or(false)
                && let Some(pkg) = p["package"].as_array()
            {
                println!(
                    "  Package  {}",
                    pkg.iter().map(s).collect::<Vec<_>>().join(" ")
                );
            }
            if let Some(login) = p["login"].as_str()
                && p["login"] != v["next_action"]
            {
                println!("  Sign in  {login}")
            }
            if let Some(next) = p["next_action"].as_str()
                && p["next_action"] != v["next_action"]
            {
                println!("  Next     {next}")
            }
        }
        if let Some(cmd) = v["scaffold"].as_str() {
            println!("\nOptional starter  {cmd}")
        }
        println!("{}", s(&v["notice"]));
    }
    if v["created"].is_string() {
        println!(
            "Created {}\nPreview arguments  {}",
            s(&v["created"]),
            v["preview_argv"]
        )
    }
    if v["status"] == "local" {
        println!(
            "Offline artifact check  ·  {} files, {} bytes\n{}\nManifest  {}",
            v["file_count"],
            v["bytes"],
            serde_json::to_string_pretty(&v["config"]).unwrap(),
            s(&v["file_manifest_sha256"])
        );
    } else if v["status"] == "review" {
        println!(
            "Review new Worker\n{}\n{} files, {} bytes\n{}\n{}\n{}\n{}\nApproval token  {}",
            serde_json::to_string_pretty(&v["plan"]).unwrap(),
            v["file_count"],
            v["bytes"],
            s(&v["exposure"]),
            s(&v["cost"]),
            s(&v["pricing"]),
            s(&v["cleanup"]),
            s(&v["approve"])
        );
    } else if v["deployment_id"].is_string() {
        println!(
            "{}  ·  {}\n  Receipt  {}\n  Version  {}\n  URL      {}",
            s(&v["name"]),
            s(&v["status"]),
            s(&v["deployment_id"]),
            s(&v["version"]),
            s(&v["url"])
        );
    }
    if let Some(next) = v["next_action"].as_str() {
        println!("\n{next}")
    }
    Ok(if v["complete"] == false {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    })
}

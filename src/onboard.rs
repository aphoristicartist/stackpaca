//! A restartable checklist. Only the CLI exposes the explicit install and live check.
use crate::{inventory, runner, setup, systems, tools::Ctx};
use serde_json::{Value, json};
use std::{collections::BTreeSet, time::Duration};

#[derive(clap::Args)]
pub struct Start {
    /// Combine roles, design IDs and provider IDs. Pin a role with postgres=neon.
    pub goal: Vec<String>,
    /// Require an explicit no-card offer on every product.
    #[arg(long, requires = "goal")]
    pub no_card: bool,
    /// Exclude known personal-only plans and flag other terms for review.
    #[arg(long, requires = "goal")]
    pub commercial: bool,
    /// Multiply sample traffic in a recurring composition (1 to 1000).
    #[arg(long, default_value_t = 1)]
    pub load: u64,
    /// Install missing packaged CLIs only. No login or deployment.
    #[arg(long, requires = "goal")]
    pub install: bool,
    /// Query authentication only for this goal. Never prints provider output.
    #[arg(long, requires = "goal")]
    pub check: bool,
    #[arg(long)]
    pub json: bool,
}

impl Start {
    /// MCP and internal callers only receive the offline entry point.
    pub fn preview(goal: Option<&str>, no_card: bool, commercial: bool, load: u64) -> Self {
        Self {
            goal: goal.map(str::to_owned).into_iter().collect(),
            no_card,
            commercial,
            load,
            install: false,
            check: false,
            json: true,
        }
    }
}

pub fn start(ctx: &Ctx, opts: &Start) -> Result<Value, String> {
    let input = opts.goal.join(" ").to_ascii_lowercase();
    let words = input
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | '+'))
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>();
    if words.is_empty() {
        if opts.install || opts.check || opts.no_card || opts.commercial || opts.load != 1 {
            return Err(
                "Supply a goal or roles, for example stackpaca start web postgres auth".into(),
            );
        }
        return Ok(
            json!({"schema_version":1,"goals":["web","api","pipeline"],"roles":systems::compose::menu(),
            "examples":["stackpaca start web postgres auth files email --no-card","stackpaca start pipeline queue postgres=neon","stackpaca start file-portal","stackpaca start web cms flags"],
            "designs":"stackpaca systems list WORDS --json","providers":"stackpaca find WORDS --json","extensions":"stackpaca extend --json",
            "next_action":"Combine roles, exact designs and provider IDs. Try stackpaca start web postgres auth files --no-card --json. Use ROLE=PROVIDER to pin a choice."}),
        );
    }
    let first = words[0];
    let single = words.len() == 1 && !opts.no_card && !opts.commercial && opts.load == 1;
    let mut deploy = None;
    let mut routes = vec![];
    let mut system = Value::Null;
    let mut composition = Value::Null;
    let mut blocked = false;
    let goal;
    if single && matches!(first, "web" | "api" | "pipeline") {
        deploy = Some(match first {
            "web" => "stackpaca deploy ./dist --name my-site --json",
            "api" => "stackpaca deploy ./demo/worker.mjs --name my-api --json",
            _ => "stackpaca deploy ./demo/worker.mjs --name my-job --schedule '0 * * * *' --json",
        });
        routes.push("cloudflare".to_string());
        goal = first.to_string();
    } else if single && let Ok(design) = systems::details(ctx, first) {
        for role in design["roles"].as_array().ok_or("Missing design roles")? {
            routes.push(
                role["provider"]
                    .as_str()
                    .ok_or("Missing provider")?
                    .to_string(),
            );
        }
        system = json!({"id":design["id"],"flow":design["flow"],"test":design["acceptance_test"],"cleanup":design["cleanup"]});
        goal = first.to_string();
    } else if single
        && let Some(p) = ctx
            .catalog
            .find(first.strip_prefix("provider/").unwrap_or(first))
    {
        routes.push(p.id.clone());
        goal = format!("provider/{}", p.id);
    } else {
        let selection = systems::compose::resolve(
            ctx,
            &words,
            systems::compose::Options {
                no_card: opts.no_card,
                commercial: opts.commercial,
                load: opts.load,
            },
        )?;
        routes = selection.providers;
        goal = selection.replay;
        blocked = selection.blocked;
        composition = selection.report;
    }
    if !composition.is_null() {
        let starter = match first.split('=').next().unwrap_or_default() {
            "web" | "site" | "website" => Some("stackpaca new web ./dist"),
            "api" => Some("stackpaca new api ./demo"),
            "pipeline" | "schedule" | "cron" => Some("stackpaca new pipeline ./demo"),
            _ => None,
        };
        composition["starter"] = json!(starter);
        composition["starter_scope"] = json!(
            "Optional local scaffold for the first role only. Implement additional integrations before previewing a deployment."
        );
    }
    let install = opts.install && !blocked;
    let check = opts.check && !blocked;
    let mut providers = vec![];
    let mut targets = vec![];
    let mut seen = BTreeSet::new();
    for id in &routes {
        let p = ctx.catalog.get(id)?;
        let account = ctx.catalog.account_id(p);
        let mut target = ctx.catalog.setup_provider(p);
        // Multiple products often duplicate a shared CLI and its login probe.
        // Prefer the account entry, including its logged-out text check.
        if let Some(parent) = p.parent.as_deref().and_then(|id| ctx.catalog.find(id))
            && let (Some(cli), Some(base)) = (&target.cli, &parent.cli)
            && cli.bin == base.bin
            && cli.login == base.login
            && cli.whoami == base.whoami
            && !base.whoami.is_empty()
        {
            target = parent;
        }
        if [id.as_str(), account, &target.id]
            .iter()
            .any(|id| ctx.catalog.overrides.contains(*id))
        {
            return Err(
                "Guided setup accepts built-in entries only. Inspect local overrides separately."
                    .into(),
            );
        }
        providers.push(json!({"provider":id,"account":account,"setup":target.id,"pricing":p.pricing,"offer":p.offer,"free_tier":p.free_tier,"caveats":p.caveats,"card_required":p.card_required,"docs":p.docs,"key_variable":p.api.as_ref().and_then(|a|a.key_env.as_ref()),"inventory":inventory::has_inventory(p),"managed_resource":crate::lifecycle::available(ctx,id)}));
        if seen.insert(target.id.clone()) {
            targets.push(target);
        }
    }
    let mut steps = vec![];
    let mut ready = true;
    let mut complete = true;
    let mut attempted = BTreeSet::new();
    let mut failed_installs = BTreeSet::new();
    let mut actions = vec![];
    for p in targets {
        let mut plan = setup::plan(p);
        let package = plan
            .install
            .clone()
            .filter(|cmd| !matches!(cmd[0].as_str(), "sh" | "bash"));
        let mut result = "skipped";
        if install
            && let Some(cmd) = &package
            && attempted.insert(plan.cli.clone())
        {
            let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
            let out = runner::capture_in(
                &cmd[0],
                &cmd[1..],
                &[],
                Duration::from_secs(300),
                Some(tmp.path()),
            );
            plan = setup::plan(p);
            result = if out.status == runner::RunStatus::Ok && plan.installed {
                "installed"
            } else {
                complete = false;
                failed_installs.insert(plan.cli.clone());
                "unverified"
            };
        }
        let verify = inventory::has_auth_check(p);
        let auth = if failed_installs.contains(&plan.cli) {
            "install_failed"
        } else if plan.cli.is_some() && !plan.installed {
            "missing_cli"
        } else if !verify {
            "manual"
        } else if check {
            inventory::status(
                &ctx.catalog,
                &ctx.config,
                std::slice::from_ref(&p.id),
                false,
                20,
            )?
            .first()
            .ok_or("No status result")?
            .auth
        } else {
            "unchecked"
        };
        let login = plan
            .login
            .as_ref()
            .filter(|_| auth != "install_failed")
            .map(|_| format!("stackpaca login {}", p.id));
        let action = match auth {
            _ if blocked => None,
            "ok" => None,
            "install_failed" => Some(format!(
                "Check the failed installation and PATH before login. Review stackpaca setup {} --json",
                p.id
            )),
            "unchecked" => Some(format!("stackpaca start {goal} --check --json")),
            "missing_cli" if package.is_some() && !install => {
                Some(format!("stackpaca start {goal} --install --check --json"))
            }
            "missing_cli" if plan.cli.as_deref() == Some("wrangler") && package.is_none() => {
                Some(format!(
                    "Install Node.js with npm from https://nodejs.org/en/download then run stackpaca start {goal} --install --check --json"
                ))
            }
            "missing_cli" => Some(format!(
                "Check installation and PATH via stackpaca setup {} --json",
                p.id
            )),
            "manual" => {
                let docs = plan.docs.as_deref().unwrap_or(&plan.signup);
                Some(match &login {
                    Some(command) => format!(
                        "If needed, sign in with {command}. Confirm access manually using {docs}"
                    ),
                    None => format!("Review account and setup in {docs}"),
                })
            }
            _ => Some(
                login
                    .clone()
                    .unwrap_or_else(|| format!("Review access at {}", plan.signup)),
            ),
        };
        if let Some(action) = &action {
            actions.push(action.clone());
            ready = false
        }
        if (check && auth != "ok") || (install && plan.cli.is_some() && !plan.installed) {
            complete = false
        }
        steps.push(json!({"provider":p.id,"signup":plan.signup,"docs":plan.docs,"cli":plan.cli,"installed":plan.installed,"package":package,"install_result":result,"auth":auth,"login":login,"key_variable":plan.api_key_env,"next_action":action}));
    }
    if !composition.is_null() {
        let covered = providers
            .iter()
            .filter(|p| p["inventory"] == true)
            .filter_map(|p| p["provider"].as_str())
            .collect::<Vec<_>>();
        let inventory_command = (!covered.is_empty()).then(|| {
            format!(
                "stackpaca inventory --provider {} --json",
                covered.join(" --provider ")
            )
        });
        composition["inventory_command"] = json!(inventory_command);
        composition["manual_inventory"] = json!(
            providers
                .iter()
                .filter(|p| p["inventory"] != true)
                .map(|p| &p["provider"])
                .collect::<Vec<_>>()
        );
        if blocked {
            complete = false;
            ready = false;
            actions.push(
                "Review composition.rejected and reduce demand or change providers before setup."
                    .into(),
            );
        } else if failed_installs.is_empty() {
            composition["check_command"] = json!(format!("stackpaca start {goal} --check --json"));
            if steps
                .iter()
                .any(|s| s["auth"] == "missing_cli" && s["package"].is_array())
            {
                composition["install_command"] =
                    json!(format!("stackpaca start {goal} --install --check --json"));
            }
            actions.push(inventory_command.unwrap_or_else(||"Review each product in its console, then replace sample demand and check current usage.".into()));
        }
    }
    let next = actions.first().cloned().unwrap_or_else(|| {
        if let Some(cmd) = deploy {
            format!("Review usage and the artifact, then preview with {cmd}")
        } else if !system.is_null() {
            format!("stackpaca systems plan {goal} --json")
        } else {
            format!("stackpaca capabilities --provider {} --json", routes[0])
        }
    });
    Ok(
        json!({"schema_version":1,"goal":goal,"system":system,"composition":composition,"can_apply":false,"providers":providers,"steps":steps,"access_verified":ready,"complete":complete,"deploy_preview":deploy,"scaffold":deploy.map(|_|format!("stackpaca new {goal} {}",if goal=="web"{"./dist"}else{"./demo"})),"next_action":next,"notice":"Sign up only if needed. Let the user finish login. Check inventory and remaining allowance before changes. An authenticated account does not establish budget or permissions."}),
    )
}

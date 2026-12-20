//! Curated systems are offline workload inputs. They contain no executable steps.
pub(crate) mod compose;
use crate::{
    money, planner,
    tools::{self, Ctx},
};
use rust_decimal::{Decimal, prelude::ToPrimitive};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    provider: String,
    role: String,
    check: String,
    #[serde(default)]
    fixed: BTreeMap<String, Value>,
    #[serde(default)]
    traffic: BTreeMap<String, Value>,
    quote: Option<Value>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct System {
    id: String,
    title: String,
    tags: Vec<String>,
    slots: Vec<Vec<String>>,
    flow: String,
    notes: String,
    test: String,
    cleanup: String,
    #[serde(default)]
    ephemeral: bool,
    #[serde(default)]
    private: bool,
}
impl System {
    fn lifetime(&self) -> &'static str {
        if self.ephemeral {
            "ephemeral"
        } else {
            "recurring"
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    roles: BTreeMap<String, Vec<String>>,
    parts: BTreeMap<String, Part>,
    system: Vec<System>,
}

struct Design {
    family: usize,
    parts: Vec<String>,
}
struct Library {
    book: Book,
    designs: BTreeMap<String, Design>,
}

impl Library {
    fn compile(book: Book) -> Result<Self, String> {
        let mut designs = BTreeMap::new();
        let mut families = BTreeSet::new();
        let mut used = BTreeSet::new();
        let valid = |s: &str| {
            !s.is_empty()
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        };
        for (index, s) in book.system.iter().enumerate() {
            if !valid(&s.id) || !families.insert(&s.id) || s.slots.is_empty() || s.tags.is_empty() {
                return Err(format!("Bad system ID or empty slots: {}", s.id));
            }
            let mut rows = vec![(s.id.clone(), Vec::<String>::new())];
            for slot in &s.slots {
                let mut expanded = vec![];
                if slot.is_empty() || rows.len().saturating_mul(slot.len()) > 256 {
                    return Err(format!("Invalid option count in {}", s.id));
                }
                for (prefix, parts) in rows {
                    for key in slot {
                        if !book.parts.contains_key(key) || !valid(key) || parts.contains(key) {
                            return Err(format!("Bad part {key} in {}", s.id));
                        }
                        used.insert(key.clone());
                        let id = if slot.len() > 1 {
                            format!("{prefix}/{key}")
                        } else {
                            prefix.clone()
                        };
                        let mut selected = parts.clone();
                        selected.push(key.clone());
                        expanded.push((id, selected));
                    }
                }
                rows = expanded;
            }
            for (id, parts) in rows {
                if designs
                    .insert(
                        id.clone(),
                        Design {
                            family: index,
                            parts,
                        },
                    )
                    .is_some()
                {
                    return Err(format!("Ambiguous design ID {id}"));
                }
            }
        }
        for (role, keys) in &book.roles {
            let mut providers = BTreeSet::new();
            if !valid(role) || families.contains(role) || keys.is_empty() {
                return Err(format!("Invalid or ambiguous role {role}"));
            }
            for key in keys {
                let part = book
                    .parts
                    .get(key)
                    .ok_or_else(|| format!("Unknown part {key} in {role}"))?;
                if part.quote.is_some() || !providers.insert(&part.provider) {
                    return Err(format!("Paid or duplicate option for {role}"));
                }
                used.insert(key.clone());
            }
        }
        if used.len() != book.parts.len() {
            return Err("Unused system part".into());
        }
        Ok(Self { book, designs })
    }

    fn lookup(&self, id: &str) -> Result<(&System, &Design), String> {
        let d = self.designs.get(id).ok_or_else(|| {
            let choices = self
                .designs
                .keys()
                .filter(|k| k.split('/').next() == Some(id))
                .cloned()
                .collect::<Vec<_>>();
            if choices.is_empty() {
                "Unknown system ID. Use search_systems or stackpaca systems list.".to_string()
            } else {
                format!("Choose an explicit variant: {}", choices.join(", "))
            }
        })?;
        Ok((&self.book.system[d.family], d))
    }
}

fn library() -> &'static Library {
    static DATA: OnceLock<Library> = OnceLock::new();
    DATA.get_or_init(|| {
        Library::compile(
            toml::from_str(include_str!("../catalog/systems.toml")).expect("embedded systems data"),
        )
        .expect("validated systems library")
    })
}
pub fn summary() -> Value {
    let lib = library();
    json!({"families":lib.book.system.len(),"combinations":lib.designs.len(),"parts":lib.book.parts.len(),
     "providers":lib.book.parts.values().map(|p|&p.provider).collect::<BTreeSet<_>>().len(),
     "offline":true,"can_apply":false})
}

fn local_hint(ctx: &Ctx, p: &crate::catalog::Provider) -> bool {
    ctx.state(p) == crate::config::AccountState::Have
        || tools::cli_installed(p)
        || ctx
            .catalog
            .auth_provider(p)
            .is_some_and(tools::cli_installed)
}

pub fn search(ctx: &Ctx, input: &Value) -> Result<Value, String> {
    let lib = library();
    let text = input["query"]
        .as_str()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let terms = text.split_whitespace().collect::<Vec<_>>();
    let providers = input["providers"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| {
            let p = ctx
                .catalog
                .get(v.as_str().ok_or("Expected a provider ID")?)?;
            Ok::<_, String>(p.id.as_str())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let offset = input["offset"].as_u64().unwrap_or_default() as usize;
    let limit = input["limit"].as_u64().unwrap_or(25).clamp(1, 100) as usize;
    let mut items = vec![];
    for (id, d) in &lib.designs {
        let family = &lib.book.system[d.family];
        if input["lifetime"]
            .as_str()
            .is_some_and(|l| l != family.lifetime())
        {
            continue;
        }
        let parts = d
            .parts
            .iter()
            .map(|k| &lib.book.parts[k])
            .collect::<Vec<_>>();
        let ids = parts
            .iter()
            .map(|p| p.provider.as_str())
            .collect::<Vec<_>>();
        if !providers.iter().all(|p| ids.contains(p)) {
            continue;
        }
        let keywords = format!(
            "{} {} {} {} {} {}",
            id,
            family.title,
            family.tags.join(" "),
            family.flow,
            ids.join(" "),
            parts
                .iter()
                .map(|p| p.role.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        )
        .to_ascii_lowercase();
        if !terms.iter().all(|word| keywords.contains(word)) {
            continue;
        }
        let mut accounts = BTreeSet::new();
        let mut hints = BTreeSet::new();
        let mut no_card = true;
        let mut recurring = true;
        let mut overridden = false;
        for provider in &ids {
            let p = ctx.catalog.get(provider)?;
            let owner = ctx.catalog.account_id(p);
            accounts.insert(owner);
            if local_hint(ctx, p) {
                hints.insert(owner);
            }
            no_card &= p.card_required == Some(false);
            recurring &= p.offer.is_free();
            overridden |=
                ctx.catalog.overrides.contains(*provider) || ctx.catalog.overrides.contains(owner);
        }
        let priced = parts.iter().any(|p| p.quote.is_some());
        if (input["no_card"] == true && (!no_card || overridden))
            || (input["configured_only"] == true && (accounts != hints || overridden))
            || (input["free_only"] == true
                && (!recurring || priced || family.ephemeral || overridden))
        {
            continue;
        }
        let rank = (
            id != text.trim(),
            overridden,
            priced,
            family.ephemeral,
            accounts.len() - hints.len(),
            accounts.len(),
            id,
        );
        let offer = if overridden {
            "override"
        } else if priced {
            "paid-example"
        } else if family.ephemeral {
            "preview"
        } else if recurring {
            "recurring"
        } else {
            "review"
        };
        items.push((rank,json!({"id":id,"family":family.id,"title":family.title,"tags":family.tags,"providers":ids,
            "lifetime":family.lifetime(),"offer":offer,"card_free_label":no_card&&!overridden,
            "accounts":accounts.len(),"configured_hints":hints.len()})));
    }
    items.sort_by_key(|(rank, _)| *rank);
    let total = items.len();
    let rows = items
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|(_, v)| v)
        .collect::<Vec<_>>();
    let end = offset + rows.len();
    Ok(
        json!({"schema_version":1,"library":summary(),"total":total,"results":rows,"next_offset":(end<total).then_some(end),
     "note":"All query words and provider IDs must match. Local hints are account records or installed tools only. Offers require eligibility checks. Use get_system for details."}),
    )
}

fn managed(part: &str) -> Option<&'static str> {
    match part {
        "branch" => Some("schema-only expiring branch in an existing Neon project"),
        "d1" | "ledger" => Some("empty D1 database"),
        _ => None,
    }
}

pub fn details(ctx: &Ctx, id: &str) -> Result<Value, String> {
    let lib = library();
    let (s, d) = lib.lookup(id)?;
    let mut roles = vec![];
    for key in &d.parts {
        let part = &lib.book.parts[key];
        let p = ctx.catalog.get(&part.provider)?;
        let account = ctx.catalog.account_id(p);
        let overridden =
            ctx.catalog.overrides.contains(&p.id) || ctx.catalog.overrides.contains(account);
        let inventory = p
            .cli
            .iter()
            .flat_map(|c| c.inventory.iter().map(|q| &q.resource))
            .collect::<Vec<_>>();
        roles.push(
            json!({"part":key,"role":part.role,"provider":p.id,"account":account,
         "auth_provider":ctx.catalog.auth_provider(p).map(|a|&a.id),"inventory":inventory,
         "cli":p.cli.as_ref().map(|c|&c.bin),"managed_resource":managed(key).filter(|_|!overridden),
         "override":overridden,"offer":p.offer,"card_required":p.card_required,"pricing":p.pricing,
         "verified":p.verified,"confidence":p.confidence,"check":part.check,
         "fixed":part.fixed,"traffic":part.traffic,"example_quote":part.quote}),
        );
    }
    let alternatives = lib
        .designs
        .iter()
        .filter(|(k, other)| other.family == d.family && k.as_str() != id)
        .map(|(k, _)| k)
        .collect::<Vec<_>>();
    Ok(
        json!({"schema_version":1,"id":id,"title":s.title,"family":s.id,"tags":s.tags,"flow":s.flow,"lifetime":s.lifetime(),
     "private_network":s.private,"notes":s.notes,"roles":roles,"acceptance_test":s.test,"cleanup":s.cleanup,
     "alternatives":alternatives,"can_apply":false,
     "next_action":"Use plan_systems with this exact ID. Managed resources cover individual parts only. Build the application, integrations and access controls separately."}),
    )
}

fn scaled(value: &Value, load: u64) -> Result<Value, String> {
    let amount = money::amount(value)?
        .checked_mul(Decimal::from(load))
        .ok_or("Load overflow")?;
    if amount.fract().is_zero() {
        Ok(json!(amount.to_u64().ok_or("Invalid generated quantity")?))
    } else {
        Ok(json!(amount.to_f64().ok_or("Invalid generated quantity")?))
    }
}

fn demand_for(part: &Part, load: u64) -> Result<Value, String> {
    let mut demand = json!(part.fixed);
    for (k, v) in &part.traffic {
        demand[k] = scaled(v, load)?;
    }
    Ok(demand)
}

pub fn plan(ctx: &Ctx, input: &Value) -> Result<Value, String> {
    let lib = library();
    let ids = input["systems"].as_array().ok_or("Choose system IDs")?;
    if ids.is_empty() || ids.len() > 8 {
        return Err("Choose one to eight system IDs".into());
    }
    let load = input["load"].as_u64().unwrap_or(1);
    if !(1..=1000).contains(&load) {
        return Err("Load must be between 1 and 1000".into());
    }
    let empty = input["assume_empty"] == true;
    if empty && input.get("usage").is_some() {
        return Err("Cannot combine observed and synthetic usage".into());
    }
    let mut usage = match input.get("usage") {
        None => serde_json::Map::new(),
        Some(v) => v
            .as_object()
            .ok_or("Usage must be an object keyed by provider")?
            .clone(),
    };
    let mut request = json!({});
    for key in [
        "budget_usd",
        "extras_usd",
        "commercial",
        "region",
        "private_network",
        "strict",
        "no_card",
    ] {
        if let Some(value) = input.get(key)
            && value != false
        {
            request[key] = value.clone();
        }
    }
    let mut parts = vec![];
    let mut seen = BTreeSet::new();
    let mut lifetimes = BTreeSet::new();
    let mut traffic = BTreeSet::new();
    let mut priced = false;
    let mut checks = Vec::new();
    for v in ids {
        let id = v.as_str().ok_or("Expected a system ID")?;
        if !seen.insert(id) {
            return Err("Duplicate system ID. Use load to increase traffic.".into());
        }
        let (s, d) = lib.lookup(id)?;
        lifetimes.insert(s.lifetime());
        if s.private {
            request["private_network"] = json!(true);
        }
        checks.push(json!({"id":id,"test":s.test,"cleanup":s.cleanup}));
        for key in &d.parts {
            let part = &lib.book.parts[key];
            let provider = &part.provider;
            let p = ctx.catalog.get(provider)?;
            if ctx.catalog.overrides.contains(provider)
                || ctx.catalog.overrides.contains(ctx.catalog.account_id(p))
            {
                return Err(format!(
                    "Built-in system cannot rely on overridden provider {provider}"
                ));
            }
            let mut c = json!({"provider":provider});
            if let Some(template) = &part.quote {
                priced = true;
                c["quote"] = template.clone();
                c["quote"]["quantity"] = scaled(&template["quantity"], load)?;
            } else {
                let demand = demand_for(part, load)?;
                for k in part.traffic.keys() {
                    traffic.insert(planner::pool(provider, k));
                }
                if empty {
                    // Mirror the implicit aggregate storage meters of the workload planner.
                    let mut used = json!({});
                    for k in part.fixed.keys().chain(part.traffic.keys()) {
                        if !k.starts_with("max_") {
                            used[k] = json!(0);
                        }
                        if let Some(aggregate) = planner::aggregate_meter(provider, k) {
                            used[aggregate] = json!(0);
                        }
                    }
                    c["used"] = used;
                } else if let Some(snapshot) = usage.remove(provider) {
                    // Apply a provider's reservations once even when multiple designs use it.
                    let map = snapshot
                        .as_object()
                        .ok_or("Usage entry must have used or reserved maps")?;
                    if map.is_empty()
                        || !map
                            .keys()
                            .all(|k| matches!(k.as_str(), "used" | "reserved"))
                    {
                        return Err("Supply used or reserved maps keyed by provider".into());
                    }
                    for (field, values) in map {
                        c[field] = values.clone();
                    }
                }
                c["demand"] = demand;
            }
            parts.push(c);
        }
    }
    if !usage.is_empty() {
        return Err(
            "Unexpected usage for a provider outside this workload or a quoted component".into(),
        );
    }
    if lifetimes.len() != 1 {
        return Err(
            "Plan previews separately from recurring systems. They have different lifetimes."
                .into(),
        );
    }
    request["lifetime"] = json!(lifetimes.first());
    request["components"] = Value::Array(parts);
    let mut result = planner::plan(ctx, &request)?;
    let mut pressure = vec![];
    for meter in result["meters"]
        .as_array()
        .ok_or("Expected workload meters")?
    {
        let name = meter["meter"].as_str().ok_or("Missing meter ID")?;
        let cap = money::amount(&meter["limit"])?;
        let demand = money::amount(&meter["demand"])?;
        let reserved = money::amount(&meter["reserved"])?;
        let used = meter["used"]
            .as_f64()
            .map(|_| money::amount(&meter["used"]))
            .transpose()?;
        let need = demand + reserved + used.unwrap_or_default();
        let pct = need / cap * Decimal::from(100);
        let variable = traffic.contains(name);
        let max_load = if variable && !demand.is_zero() {
            let available = (cap - reserved - used.unwrap_or_default()).max(Decimal::ZERO);
            (available * Decimal::from(load) / demand).floor().to_u64()
        } else {
            None
        };
        pressure.push((
            pct,
            json!({"meter":name,"percent":pct.round_dp(2).to_f64(),
            "load_sensitive":variable,"max_whole_load":max_load,"usage_missing":used.is_none(),
            "exceeded":need>cap}),
        ));
    }
    pressure.sort_by_key(|a| std::cmp::Reverse(a.0));
    let first = pressure
        .iter()
        .filter_map(|(_, row)| row["max_whole_load"].as_u64().map(|limit| (limit, row)))
        .min_by_key(|(n, _)| *n);
    result["first_traffic_limit"] = json!(first.map(|(_, row)| row));
    result["pressure"] = json!(pressure.into_iter().map(|(_, v)| v).collect::<Vec<_>>());
    result["workload"] = request;
    result["systems"] = json!(ids);
    result["checks"] = json!(checks);
    result["load"] = json!(load);
    result["usage_basis"] = json!(if empty {
        "synthetic_empty"
    } else if input.get("usage").is_some() {
        "caller_supplied"
    } else {
        "unknown"
    });
    result["example_quote"] = json!(priced);
    result["model_scope"] = json!(
        "Independent sample deployments in one scope per product. Multipliers scale traffic and quoted quantity only. Pressure excludes missing usage and can understate demand. A limit is per meter, never a whole-system capacity guarantee. Check get_system for prerequisites. Replace example rates."
    );
    Ok(result)
}

use crate::{emit, print_json, read_json};
use clap::{Args, Subcommand};
use std::process::ExitCode;

#[derive(Subcommand)]
pub enum Command {
    /// Write a standalone interactive HTML explorer to stdout. Redirect to systems.html.
    Explore,
    /// Search by goal, provider or architecture. Query words are combined with AND.
    #[command(visible_alias = "find")]
    List {
        words: Vec<String>,
        #[arg(long = "provider")]
        providers: Vec<String>,
        /// Only designs with recurring allowances, excluding paid examples.
        #[arg(long)]
        free: bool,
        /// Require an explicit card-free label for every product.
        #[arg(long)]
        no_card: bool,
        /// Require local hints on all accounts. No login checks.
        #[arg(long)]
        configured: bool,
        #[arg(long,value_parser=["recurring","ephemeral"])]
        lifetime: Option<String>,
        #[arg(long, default_value_t = 25)]
        limit: u32,
        #[arg(long, default_value_t = 0)]
        offset: u32,
    },
    /// Show data flow, roles, provider checks, acceptance test and cleanup.
    Show { id: String },
    /// Evaluate one or more exact design IDs together. Does not provision.
    Plan(PlanArgs),
    /// Rank combinations across families or exact IDs. Up to 256 combinations.
    Compare {
        #[command(flatten)]
        options: PlanArgs,
        #[arg(long, default_value_t = 15)]
        limit: u32,
        #[arg(long, default_value_t = 0)]
        offset: u32,
    },
    /// Emit the editable workload accepted by stackpaca plan --file -.
    Export(PlanArgs),
}

#[derive(Args, serde::Serialize)]
pub struct PlanArgs {
    #[arg(required = true)]
    systems: Vec<String>,
    /// Scale traffic meters and paid quantities, leaving fixed allocations unchanged.
    #[arg(long, default_value_t = 1)]
    load: u32,
    /// Synthetic demonstration only. Never use as evidence of available resources.
    #[arg(long, conflicts_with = "usage_file")]
    assume_empty: bool,
    /// Map provider IDs to used and reserved meter maps.
    #[arg(long)]
    #[serde(skip)]
    usage_file: Option<std::path::PathBuf>,
    #[arg(long)]
    budget_usd: Option<f64>,
    #[arg(long)]
    extras_usd: Option<f64>,
    #[arg(long)]
    region: Option<String>,
    #[arg(long)]
    commercial: bool,
    #[arg(long)]
    private_network: bool,
    #[arg(long)]
    no_card: bool,
    #[arg(long)]
    strict: bool,
}

pub fn run(ctx: &mut Ctx, command: Option<Command>, machine: bool) -> Result<ExitCode, String> {
    let page = match &command {
        Some(Command::Compare { limit, offset, .. }) => Some((*limit, *offset)),
        _ => None,
    };
    let export = matches!(command, Some(Command::Export(_)));
    let (name, mut args) = match command {
        Some(Command::Explore) => return explore(machine),
        None => ("search_systems", json!({})),
        Some(Command::List {
            words,
            providers,
            free,
            no_card,
            configured,
            lifetime,
            limit,
            offset,
        }) => (
            "search_systems",
            json!({"query":words.join(" "),"providers":providers,"free_only":free,"no_card":no_card,
                   "configured_only":configured,"lifetime":lifetime,"limit":limit,"offset":offset}),
        ),
        Some(Command::Show { id }) => ("get_system", json!({"id":id})),
        Some(Command::Plan(p) | Command::Export(p) | Command::Compare { options: p, .. }) => {
            if p.budget_usd.is_some_and(|n| !n.is_finite())
                || p.extras_usd.is_some_and(|n| !n.is_finite())
            {
                return Err("Use a finite budget and extras".into());
            }
            let mut args = json!(p);
            if let Some(path) = p.usage_file {
                let usage = read_json(&path)?;
                if !usage.is_object() {
                    return Err("Usage must be an object keyed by provider".into());
                }
                args["usage"] = usage;
            }
            if let Some((limit, offset)) = page {
                args["limit"] = json!(limit);
                args["offset"] = json!(offset);
                ("compare_systems", args)
            } else {
                ("plan_systems", args)
            }
        }
    };
    if let Some(map) = args.as_object_mut() {
        map.retain(|_, v| !v.is_null());
    }
    let result = tools::call(ctx, name, &args, tools::Access::CatalogOnly)?;
    if export {
        print_json(&result["workload"])?;
        return Ok(ExitCode::SUCCESS);
    }
    if machine {
        return emit(result);
    }
    show_text(name, &result);
    Ok(if result["decision"] == "blocked" {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    })
}

// Use only embedded data. Never include local account names, inventory, overrides or paths.
fn explore(machine: bool) -> Result<ExitCode, String> {
    use std::io::Write;
    let ctx = Ctx {
        catalog: crate::catalog::Catalog::load(None)?,
        config: Default::default(),
        config_path: Default::default(),
    };
    let lib = library();
    let mut rows = Vec::new();
    for id in lib.designs.keys() {
        let mut row = details(&ctx, id)?;
        let simulation = plan(&ctx, &json!({"systems":[id],"assume_empty":true}))?;
        let meters = simulation["meters"].as_array().ok_or("Missing meters")?;
        let mut metrics = vec![];
        for level in simulation["pressure"]
            .as_array()
            .ok_or("Missing pressure")?
        {
            let meter = meters
                .iter()
                .find(|m| m["meter"] == level["meter"])
                .ok_or("Missing meter")?;
            metrics.push(json!({"id":meter["meter"],"limit":meter["limit"],"base":meter["demand"],"variable":level["load_sensitive"]}));
        }
        row["metrics"] = json!(metrics);
        row["unknowns"] = simulation["unknowns"].clone();
        row["quoted"] = simulation["known_subtotal_usd"].clone();
        rows.push(row);
    }
    let data = json!({"schema_version":1,"version":env!("CARGO_PKG_VERSION"),"library":summary(),"designs":rows});
    if machine {
        print_json(&data)?;
    } else {
        let source = data
            .to_string()
            .replace('<', "\\u003c")
            .replace('>', "\\u003e")
            .replace('&', "\\u0026");
        let page = include_str!("explorer.html").replacen("__OFFLINE_DATA__", &source, 1);
        std::io::stdout()
            .lock()
            .write_all(page.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    Ok(ExitCode::SUCCESS)
}

fn show_text(name: &str, v: &Value) {
    fn field<'a>(v: &'a Value, k: &str) -> &'a str {
        v[k].as_str().unwrap_or("-")
    }
    let join = |v: &Value| {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(" + ")
    };
    match name {
        "compare_systems" => {
            println!(
                "{} alternatives at {}× traffic · synthetic empty usage = {}",
                v["total"], v["load"], v["assume_empty"]
            );
            for r in v["results"].as_array().into_iter().flatten() {
                println!(
                    "  {:<23} {}    ({} checks)",
                    field(r, "decision"),
                    join(&r["systems"]),
                    r["unknown_count"]
                );
                for reason in r["rejected"].as_array().into_iter().flatten() {
                    println!("    {}", reason.as_str().unwrap_or_default());
                }
            }
            if let Some(next) = v["next_offset"].as_u64() {
                println!("More results with --offset {next}");
            }
            println!("{}", field(v, "note"));
        }
        "search_systems" => {
            println!(
                "{} matches · {} designs in {} families",
                v["total"], v["library"]["combinations"], v["library"]["families"]
            );
            for r in v["results"].as_array().into_iter().flatten() {
                println!(
                    "  {:<36} {:<12} {}\n    {}",
                    field(r, "id"),
                    field(r, "offer"),
                    field(r, "title"),
                    join(&r["providers"])
                );
            }
            if let Some(next) = v["next_offset"].as_u64() {
                println!("More results with --offset {next}");
            }
            println!("stackpaca systems show ID    ·    stackpaca systems plan ID --assume-empty");
        }
        "get_system" => {
            println!(
                "{}  ·  {}\n{}\n{}\n",
                field(v, "title"),
                field(v, "lifetime"),
                field(v, "flow"),
                field(v, "notes")
            );
            for role in v["roles"].as_array().into_iter().flatten() {
                println!(
                    "{}   {}\n  {}\n  {}",
                    field(role, "provider"),
                    field(role, "role"),
                    field(role, "check"),
                    field(role, "pricing")
                );
                if let Some(r) = role["managed_resource"].as_str() {
                    println!("  Managed action available for {r}");
                }
            }
            println!(
                "\nTest    {}\nRetire  {}\nPlan    stackpaca systems plan {}",
                field(v, "acceptance_test"),
                field(v, "cleanup"),
                field(v, "id")
            );
            if v["alternatives"].as_array().is_some_and(|r| !r.is_empty()) {
                println!(
                    "Variants    {}",
                    join(&v["alternatives"]).replace(" + ", ", ")
                );
            }
        }
        _ => {
            println!(
                "{}  ·  {}× traffic  ·  {}\n{}",
                join(&v["systems"]),
                v["load"],
                field(v, "usage_basis"),
                field(v, "decision")
            );
            for r in v["pressure"].as_array().into_iter().flatten() {
                println!(
                    "  {:>8}%  {}{}{}",
                    r["percent"],
                    field(r, "meter"),
                    if r["exceeded"] == true { "  OVER" } else { "" },
                    if r["usage_missing"] == true {
                        "  + unknown use"
                    } else {
                        ""
                    }
                );
            }
            let first = &v["first_traffic_limit"];
            if let Some(n) = first["max_whole_load"].as_u64() {
                println!(
                    "Tightest traffic allowance   {} at up to {n}× base traffic",
                    field(first, "meter")
                );
            }
            if v["example_quote"] == true || v["known_subtotal_usd"].as_f64().unwrap_or(0.) > 0. {
                println!(
                    "Illustrative subtotal   USD {} before unknowns",
                    field(v, "known_subtotal_exact")
                );
            }
            for key in ["rejected", "unknowns"] {
                for row in v[key].as_array().into_iter().flatten() {
                    println!("  • {}", row.as_str().unwrap_or_default());
                }
            }
            println!("{}", field(v, "model_scope"));
        }
    }
}

/// Expand each requested family independently. Cross-family products are additive,
/// with shared meters re-evaluated for every concrete selection.
pub fn compare(ctx: &Ctx, input: &Value) -> Result<Value, String> {
    let lib = library();
    let selectors = input["systems"].as_array().ok_or("Expected systems")?;
    if selectors.is_empty() || selectors.len() > 8 {
        return Err("Select one to eight families or exact designs".into());
    }
    let mut choices = vec![Vec::<&str>::new()];
    let mut providers = BTreeSet::new();
    let mut families = BTreeSet::new();
    for selector in selectors {
        let name = selector.as_str().ok_or("Expected a family or design ID")?;
        let family = name.split('/').next().unwrap_or_default();
        if !families.insert(family) {
            return Err("Select each family once for comparison. Use plan_systems to combine exact variants.".into());
        }
        let options = lib
            .designs
            .iter()
            .filter(|(key, d)| key.as_str() == name || lib.book.system[d.family].id == name)
            .collect::<Vec<_>>();
        if options.is_empty() {
            return Err("Unknown variant or family. Check search_systems.".into());
        }
        if choices.len() * options.len() > 256 {
            return Err("More than 256 combinations. Pin one or more exact variants.".into());
        }
        let mut rows = vec![];
        for (id, d) in options {
            for part in &d.parts {
                providers.insert(lib.book.parts[part].provider.as_str());
            }
            for existing in &choices {
                let mut ids = existing.clone();
                ids.push(id.as_str());
                rows.push(ids);
            }
        }
        choices = rows;
    }
    if let Some(usage) = input.get("usage")
        && usage
            .as_object()
            .is_none_or(|m| m.keys().any(|id| !providers.contains(id.as_str())))
    {
        return Err("Usage must be keyed by providers in this selection".into());
    }
    let mut ranked = Vec::new();
    let mut counts = BTreeMap::new();
    for ids in choices {
        let mut args = input.clone();
        args["systems"] = json!(ids);
        let mut current = BTreeSet::new();
        for id in &ids {
            for part in &lib.designs[*id].parts {
                current.insert(lib.book.parts[part].provider.as_str());
            }
        }
        if let Some(snapshot) = args.get_mut("usage").and_then(Value::as_object_mut) {
            snapshot.retain(|key, _| current.contains(key.as_str()));
        }
        let report = plan(ctx, &args)?;
        let decision = report["decision"]
            .as_str()
            .ok_or("Missing workload decision")?;
        *counts.entry(decision.to_owned()).or_insert(0usize) += 1;
        let rejected = report["rejected"].as_array().map_or(0, Vec::len);
        let gaps = report["unknowns"].as_array().map_or(0, Vec::len);
        let status = match decision {
            "fits_declared_meters" => 0,
            "conditional" => 1,
            _ if rejected == 0 => 2,
            _ => 3,
        };
        let accounts = current
            .iter()
            .map(|id| ctx.catalog.get(id).map(|p| ctx.catalog.account_id(p)))
            .collect::<Result<BTreeSet<_>, _>>()?;
        let hints = accounts
            .iter()
            .filter(|id| ctx.catalog.find(id).is_some_and(|p| local_hint(ctx, p)))
            .count();
        let price = report["known_subtotal_exact"]
            .as_str()
            .and_then(|n| Decimal::from_str_exact(n).ok())
            .ok_or("Invalid subtotal")?;
        let rank = (
            status,
            rejected,
            price,
            gaps,
            accounts.len() - hints,
            accounts.len(),
            ids.clone(),
        );
        let row = json!({"systems":ids,"providers":current,"decision":decision,
           "known_subtotal_exact":report["known_subtotal_exact"],"example_quote":report["example_quote"],
           "first_traffic_limit":report["first_traffic_limit"],"rejected":report["rejected"],
           "unknown_count":gaps,"accounts":accounts.len(),"configured_hints":hints});
        ranked.push((rank, row));
    }
    ranked.sort_by(|a, b| a.0.cmp(&b.0));
    let total = ranked.len();
    let best = &ranked.first().ok_or("No combinations")?.1;
    let decision = best["decision"].clone();
    let candidate = if decision == "blocked" {
        Value::Null
    } else {
        best["systems"].clone()
    };
    let offset = input["offset"].as_u64().unwrap_or_default() as usize;
    let limit = input["limit"].as_u64().unwrap_or(15).clamp(1, 25) as usize;
    let rows = ranked
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|(_, r)| r)
        .collect::<Vec<_>>();
    let end = offset + rows.len();
    Ok(
        json!({"schema_version":1,"can_apply":false,"decision":decision,"candidate":candidate,
      "total":total,"counts":counts,"results":rows,"next_offset":(end<total).then_some(end),
      "assume_empty":input["assume_empty"]==true,"load":input["load"].as_u64().unwrap_or(1),
      "note":"Ranks modeled decisions, rejections, known subtotal, unknown count and local setup hints. Costs may be incomplete. Run plan_systems for the exact IDs with the same assumptions to see every gap."}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_builtin_goal_has_offline_access_guidance() {
        let ctx = Ctx {
            catalog: crate::catalog::Catalog::load(None).unwrap(),
            config: Default::default(),
            config_path: Default::default(),
        };
        let designs = library().designs.keys().cloned();
        let providers = ctx
            .catalog
            .providers
            .iter()
            .map(|p| format!("provider/{}", p.id));
        for goal in designs.chain(providers) {
            let result = crate::onboard::start(
                &ctx,
                &crate::onboard::Start::preview(Some(&goal), false, false, 1),
            )
            .unwrap();
            assert_eq!(result["goal"], goal);
            assert!(result["next_action"].is_string());
            assert_eq!(result["access_verified"], false);
            let steps = result["steps"].as_array().unwrap();
            assert!(!steps.is_empty());
            for p in result["providers"].as_array().unwrap() {
                assert_eq!(
                    steps.iter().filter(|s| s["provider"] == p["setup"]).count(),
                    1,
                    "{goal}"
                );
            }
        }
    }
    #[test]
    fn every_pinned_role_resolves_to_a_metered_recurring_product() {
        let ctx = Ctx {
            catalog: crate::catalog::Catalog::load(None).unwrap(),
            config: Default::default(),
            config_path: Default::default(),
        };
        let menu = compose::menu();
        for (role, ids) in menu.as_object().unwrap() {
            for id in ids.as_array().unwrap() {
                let product = ctx.catalog.get(id.as_str().unwrap()).unwrap();
                assert!(product.offer.is_free());
                assert!(planner::metering(&ctx, &product.id).is_some());
                let goal = format!("{role}={}", product.id);
                let args = crate::onboard::Start::preview(Some(&goal), false, false, 1);
                let plan = crate::onboard::start(&ctx, &args).unwrap();
                assert_eq!(plan["goal"], goal);
                assert_eq!(plan["providers"][0]["provider"], *id);
                assert_eq!(plan["composition"]["rejected"], json!([]), "{goal}");
                assert_eq!(plan["composition"]["compared"], 1);
                assert_eq!(plan["can_apply"], false);
            }
        }
    }
    #[test]
    fn every_design_has_valid_pricing_and_meters() {
        let ctx = Ctx {
            catalog: crate::catalog::Catalog::load(None).unwrap(),
            config: Default::default(),
            config_path: Default::default(),
        };
        let lib = library();
        for (id, d) in &lib.designs {
            let family = &lib.book.system[d.family];
            assert!(
                !family.notes.is_empty() && !family.test.is_empty() && !family.cleanup.is_empty()
            );
            for key in &d.parts {
                let part = &lib.book.parts[key];
                let p = ctx.catalog.get(&part.provider).unwrap();
                assert_eq!(p.id, part.provider);
                assert!(p.pricing.is_some() && !part.check.is_empty(), "{id}");
                assert!(
                    p.offer.is_free() || part.quote.is_some() || family.ephemeral,
                    "{id}"
                );
                assert!(
                    part.fixed.keys().all(|k| !part.traffic.contains_key(k)),
                    "{id}"
                );
                if part.quote.is_none() {
                    assert!(planner::metering(&ctx, &p.id).is_some(), "{id}");
                }
            }
            for load in [1, 1000] {
                let result = plan(
                    &ctx,
                    &json!({"systems":[id],"load":load,"assume_empty":true}),
                )
                .unwrap_or_else(|e| panic!("{id}: {e}"));
                assert_eq!(result["can_apply"], false);
                if load == 1 {
                    assert_eq!(result["rejected"], json!([]), "{id}");
                }
                let roundtrip = planner::plan(&ctx, &result["workload"]).unwrap();
                assert_eq!(result["meters"], roundtrip["meters"]);
            }
        }
    }
}

//! Resolve a mixed onboarding request entirely offline. Compare the full selection
//! before choosing any installer. Only canonical catalog IDs reach replay commands.
use super::{Ctx, demand_for, library, local_hint, planner};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub struct Options {
    pub no_card: bool,
    pub commercial: bool,
    pub load: u64,
}

pub struct Selection {
    pub providers: Vec<String>,
    pub replay: String,
    pub report: Value,
    pub blocked: bool,
}

pub fn menu() -> Value {
    let book = &library().book;
    let roles: serde_json::Map<_, _> = book
        .roles
        .iter()
        .map(|(role, keys)| {
            (
                role.clone(),
                json!(
                    keys.iter()
                        .map(|k| &book.parts[k].provider)
                        .collect::<Vec<_>>()
                ),
            )
        })
        .collect();
    Value::Object(roles)
}

struct Choice {
    pin: String,
    design: Option<String>,
    private: bool,
    // A direct product is a setup request without a fabricated workload.
    items: Vec<(String, Option<String>)>,
}

fn options(ctx: &Ctx, word: &str) -> Result<(String, Vec<Choice>), String> {
    let lib = library();
    let book = &lib.book;
    let (label, pin) = word
        .split_once('=')
        .map_or((word, None), |(a, b)| (a, Some(b)));
    let role = match label {
        "site" | "website" => "web",
        "cron" | "schedule" => "pipeline",
        "db" => "database",
        "postgresql" => "postgres",
        "login" => "auth",
        "files" | "uploads" => "storage",
        "cache" => "redis",
        "mail" => "email",
        "chat" | "websockets" => "live",
        "feature-flags" => "flags",
        "bot-protection" => "captcha",
        _ => label,
    };
    if let Some(keys) = book.roles.get(role) {
        let mut choices = vec![];
        for key in keys {
            let id = &book.parts[key].provider;
            if pin.is_some_and(|p| p != id) {
                continue;
            }
            choices.push(Choice {
                pin: format!("{role}={id}"),
                design: None,
                private: role == "vpn",
                items: vec![(id.clone(), Some(key.clone()))],
            });
        }
        if choices.is_empty() {
            let names = keys
                .iter()
                .map(|k| book.parts[k].provider.as_str())
                .collect::<Vec<_>>();
            return Err(format!(
                "Unknown choice for {role}. Choose {} or use provider/ID for custom setup.",
                names.join(", ")
            ));
        }
        return Ok((role.to_string(), choices));
    }
    if pin.is_some() {
        return Err("Use ROLE=PROVIDER from stackpaca start --json".into());
    }
    // Keep a selected family variant on the composition path on replay, even
    // when it is the only item and has no filters.
    let forced_design = word.starts_with("system/");
    let word = word.strip_prefix("system/").unwrap_or(word);
    let mut variants = vec![];
    for (id, d) in &lib.designs {
        let family = &book.system[d.family];
        if id != word && family.id != word {
            continue;
        }
        if family.ephemeral || d.parts.iter().any(|k| book.parts[k].quote.is_some()) {
            continue;
        }
        variants.push(Choice {
            pin: format!("system/{id}"),
            design: Some(id.clone()),
            private: family.private,
            items: d
                .parts
                .iter()
                .map(|k| (book.parts[k].provider.clone(), Some(k.clone())))
                .collect(),
        });
    }
    let family = word.split('/').next().unwrap_or(word);
    if forced_design || book.system.iter().any(|s| s.id == family) {
        if variants.is_empty() {
            return Err(format!(
                "No recurring design for {word}. Inspect stackpaca systems list {family} --json and plan previews or paid workloads separately."
            ));
        }
        return Ok((family.into(), variants));
    }
    let id = &ctx
        .catalog
        .get(word.strip_prefix("provider/").unwrap_or(word))?
        .id;
    let name = format!("provider/{id}");
    Ok((
        name.clone(),
        vec![Choice {
            pin: name,
            design: None,
            private: false,
            items: vec![(id.clone(), None)],
        }],
    ))
}

fn eligible(ctx: &Ctx, id: &str, opts: Options) -> Result<(), String> {
    let p = ctx.catalog.get(id)?;
    let reason = if ctx.catalog.overrides.contains(id)
        || ctx.catalog.overrides.contains(ctx.catalog.account_id(p))
    {
        "local override"
    } else if !p.offer.is_free() {
        "no standalone recurring free offer"
    } else if opts.no_card && p.card_required != Some(false) {
        "card-free access unconfirmed"
    } else if opts.commercial && planner::personal_only(id) {
        "personal use only"
    } else {
        return Ok(());
    };
    Err(format!("{id} ({reason})"))
}

fn workload(row: &[&Choice], opts: Options) -> Result<Value, String> {
    let book = &library().book;
    let mut components = vec![];
    for (provider, key) in row.iter().flat_map(|c| &c.items) {
        let demand = match key {
            Some(k) => demand_for(&book.parts[k], opts.load)?,
            None => json!({}),
        };
        components.push(json!({"provider":provider,"demand":demand}));
    }
    // Auth, private files and live updates can use the same Supabase project as
    // Postgres. Add it once if no selected design already allocates a project.
    if !components
        .iter()
        .any(|c| c["provider"] == "supabase" && c["demand"]["active_projects"].is_number())
        && let Some(c) = components.iter_mut().find(|c| {
            c["provider"] == "supabase" && c["demand"].as_object().is_some_and(|d| !d.is_empty())
        })
    {
        c["demand"]["active_projects"] = json!(1);
    }
    Ok(
        json!({"components":components,"no_card":opts.no_card,"commercial":opts.commercial,
        "private_network":row.iter().any(|c|c.private),"lifetime":"recurring"}),
    )
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    blocked: bool,
    rejected: usize,
    card_or_unknown: usize,
    missing: usize,
    accounts: usize,
    products: usize,
    gaps: usize,
}

fn rank(ctx: &Ctx, row: &[&Choice], opts: Options) -> Result<Rank, String> {
    let request = workload(row, opts)?;
    let report = planner::plan(ctx, &request)?;
    let mut accounts = BTreeSet::new();
    let mut configured = BTreeSet::new();
    let mut cards = BTreeSet::new();
    let mut products = BTreeSet::new();
    for (id, _) in row.iter().flat_map(|c| &c.items) {
        let p = ctx.catalog.get(id)?;
        let account = ctx.catalog.account_id(p);
        accounts.insert(account);
        products.insert(&p.id);
        if local_hint(ctx, p) {
            configured.insert(account);
        }
        if p.card_required != Some(false) {
            cards.insert(account);
        }
    }
    // Keep the curated order on a tie. Hints never count as verified access.
    Ok(Rank {
        blocked: report["decision"] == "blocked",
        rejected: report["rejected"].as_array().map_or(0, Vec::len),
        card_or_unknown: cards.len(),
        missing: accounts.len() - configured.len(),
        accounts: accounts.len(),
        products: products.len(),
        gaps: report["unknowns"].as_array().map_or(0, Vec::len),
    })
}

pub fn resolve(ctx: &Ctx, words: &[&str], opts: Options) -> Result<Selection, String> {
    if !(1..=16).contains(&words.len()) || !(1..=1000).contains(&opts.load) {
        return Err("Choose 1 to 16 items and a load between 1 and 1000".into());
    }
    let mut labels = BTreeSet::new();
    let mut slots = vec![];
    let mut excluded = BTreeSet::new();
    let mut count = 1u64;
    for word in words {
        if !word.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'/' | b'=')
        }) {
            return Err("Use role names or provider IDs from stackpaca start --json".into());
        }
        let (label, choices) = options(ctx, word)?;
        if !labels.insert(label.clone()) {
            return Err(format!(
                "Repeated {label}. Choose one option per role or family."
            ));
        }
        let mut reasons = BTreeSet::new();
        let choices = choices
            .into_iter()
            .filter(|choice| {
                for (id, _) in &choice.items {
                    if let Err(reason) = eligible(ctx, id, opts) {
                        reasons.insert(reason);
                        return false;
                    }
                }
                true
            })
            .collect::<Vec<_>>();
        if choices.is_empty() {
            return Err(format!(
                "No eligible option for {label}. {}. Inspect stackpaca start --json for other roles.",
                reasons.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        excluded.extend(reasons);
        count = count.saturating_mul(choices.len() as u64);
        slots.push(choices);
    }
    let mut rows = vec![vec![]];
    // Score all small mixes. For a large product, retain the strongest partial
    // selections before expanding the next slot. Always score full workloads
    // again, disclose pruning and keep the exact pins for replay.
    for (index, slot) in slots.iter().enumerate() {
        rows = rows
            .into_iter()
            .flat_map(|prefix| {
                slot.iter().map(move |choice| {
                    let mut row = prefix.clone();
                    row.push(choice);
                    row
                })
            })
            .collect();
        if count > 512 && rows.len() > 32 && index + 1 < slots.len() {
            let mut partial = rows
                .into_iter()
                .map(|row| Ok((rank(ctx, &row, opts)?, row)))
                .collect::<Result<Vec<_>, String>>()?;
            partial.sort_by(|a, b| a.0.cmp(&b.0));
            rows = partial.into_iter().take(32).map(|(_, row)| row).collect();
        }
    }
    let mut ranked = rows
        .into_iter()
        .map(|row| Ok((rank(ctx, &row, opts)?, row)))
        .collect::<Result<Vec<_>, String>>()?;
    ranked.sort_by(|a, b| a.0.cmp(&b.0));
    let mut flags = String::new();
    if opts.no_card {
        flags.push_str(" --no-card");
    }
    if opts.commercial {
        flags.push_str(" --commercial");
    }
    if opts.load != 1 {
        flags.push_str(&format!(" --load {}", opts.load));
    }
    let pins = |row: &[&Choice]| {
        row.iter()
            .map(|c| c.pin.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (_, row) = &ranked[0];
    let pinned_goal = pins(row);
    let replay = format!("{pinned_goal}{flags}");
    let request = workload(row, opts)?;
    let plan = planner::plan(ctx, &request)?;
    let blocked = plan["decision"] == "blocked";
    let alternatives = ranked
        .iter()
        .skip(1)
        .filter(|(rank, _)| !rank.blocked)
        .take(3)
        .map(|(_, row)| format!("stackpaca start {}{flags} --json", pins(row)))
        .collect::<Vec<_>>();
    let mut providers = vec![];
    let mut roles = vec![];
    let mut designs = vec![];
    let book = &library().book;
    for c in row {
        if let Some(id) = &c.design {
            let (s, _) = library().lookup(id)?;
            designs.push(json!({"id":id,"flow":s.flow,"test":s.test,"cleanup":s.cleanup}));
        }
        for (id, key) in &c.items {
            if !providers.contains(id) {
                providers.push(id.clone());
            }
            let part = key.as_ref().map(|k| &book.parts[k]);
            roles.push(json!({"choice":c.pin,"provider":id,"part":key,
                "role":part.map_or("Custom provider setup",|p|&p.role),
                "check":part.map_or("Supply real demand and verify integration with the other components.",|p|&p.check)}));
        }
    }
    let report = json!({"compared":ranked.len(),"eligible_combinations":count,"exhaustive":ranked.len() as u64==count,"excluded":excluded,"alternatives":alternatives,
        "roles":roles,"designs":designs,"workload":request,"load":opts.load,
        "decision":plan["decision"],"unknowns":plan["unknowns"],"rejected":plan["rejected"],
        "meters":plan["meters"],"can_apply":false,"preview":format!("stackpaca start {replay} --json"),
        "start_goal_args":{"goal":pinned_goal,"no_card":opts.no_card,"commercial":opts.commercial,"load":opts.load},
        "assumptions":"Sample demand and unknown current usage. Ranking avoids blocked workloads, then favors explicit card-free access, local setup hints and fewer accounts. Validate cross-service compatibility, usage and costs before deployment."});
    Ok(Selection {
        providers,
        replay,
        report,
        blocked,
    })
}

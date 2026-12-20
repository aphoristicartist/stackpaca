//! Local workload planning. Quotas are scoped, never account balance assertions.
use crate::{
    catalog::Offer,
    inventory, money, runner,
    tools::{self, Ctx},
};
use rust_decimal::{Decimal, prelude::ToPrimitive};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
    time::Duration,
};
use time::{Date, Month, OffsetDateTime};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    behavior: String,
    #[serde(default)]
    regions: Vec<String>,
    pub(crate) meters: BTreeMap<String, u64>,
}
pub fn limits() -> &'static BTreeMap<String, Limits> {
    static ALL: OnceLock<BTreeMap<String, Limits>> = OnceLock::new();
    ALL.get_or_init(|| {
        toml::from_str(include_str!("../catalog/limits.toml")).expect("validated quota catalog")
    })
}
pub fn validate_checked_on(date: &str) -> Result<(), String> {
    if date.len() != 10
        || date.as_bytes()[4] != b'-'
        || date.as_bytes()[7] != b'-'
        || !date
            .bytes()
            .enumerate()
            .all(|(i, b)| matches!(i, 4 | 7) || b.is_ascii_digit())
        || age_days(date).is_none()
    {
        return Err("Expected a valid source check date in YYYY-MM-DD format".into());
    }
    Ok(())
}
pub fn age_days(s: &str) -> Option<i64> {
    let mut parts = s.split('-');
    let date = Date::from_calendar_date(
        parts.next()?.parse().ok()?,
        Month::try_from(parts.next()?.parse::<u8>().ok()?).ok()?,
        parts.next()?.parse().ok()?,
    )
    .ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((OffsetDateTime::now_utc().date() - date).whole_days())
}
pub fn metering(ctx: &Ctx, id: &str) -> Option<&'static Limits> {
    if ctx.catalog.overrides.contains(id) {
        None
    } else {
        limits().get(id)
    }
}
pub fn capabilities(ctx: &Ctx, id: Option<&str>, access: tools::Access) -> Result<Value, String> {
    let managed = crate::lifecycle::MANAGED
        .into_iter()
        .filter(|id| crate::lifecycle::available(ctx, id))
        .collect::<Vec<_>>();
    let mut live_usage = Vec::new();
    if ctx
        .catalog
        .find("aws")
        .is_some_and(|p| ctx.catalog.trusted(p))
    {
        live_usage.push("aws");
    }
    live_usage.extend_from_slice(&managed);
    if let Some(id) = id {
        let p = ctx.catalog.get(id)?;
        return Ok(
            json!({"schema_version":1,"provider":p.id,"account":ctx.catalog.account_id(p),
           "auth_provider":ctx.catalog.auth_provider(p).map(|x|&x.id),
           "cli":p.cli.as_ref().map(|c|&c.bin),"cli_installed":tools::cli_installed(p),
           "inventory":p.cli.iter().flat_map(|c|c.inventory.iter().map(|q|&q.resource)).collect::<Vec<_>>(),
           "meters":metering(ctx,&p.id),"pricing":p.pricing,"verified":p.verified,
           "age_days":p.verified.as_deref().and_then(age_days),"confidence":p.confidence,
           "live_usage":live_usage.contains(&p.id.as_str()),"managed":managed.contains(&p.id.as_str()),
           "trusted":ctx.catalog.trusted(p),"writes_enabled":matches!(access,tools::Access::Full|tools::Access::ApprovedOnly),"access":access}),
        );
    }
    let providers = &ctx.catalog.providers;
    let count =
        |pred: fn(&crate::catalog::Provider) -> bool| providers.iter().filter(|p| pred(p)).count();
    Ok(
        json!({"schema_version":1,"version":env!("CARGO_PKG_VERSION"),"entries":providers.len(),
      "systems":crate::systems::summary(),"categories":crate::catalog::CATEGORIES.len(),"recurring":count(|p|p.offer.is_free()),
      "inventory":count(inventory::has_inventory),"auth_direct":count(inventory::has_auth_check),
      "cli":count(|p|p.cli.is_some()),"metered_profiles":limits().keys().filter(|k|metering(ctx,k).is_some()).collect::<Vec<_>>(),
      "cli_deploy":(!ctx.catalog.overrides.contains("cloudflare")).then(||json!({"provider":"cloudflare","create_only":["web","api","pipeline"],"guide":"stackpaca guide deploy"})),
      "agent_extensions":crate::hosts::extensions(),"managed":managed,"live_usage":live_usage,"writes_enabled":matches!(access,tools::Access::Full|tools::Access::ApprovedOnly),"access":access,
      "tools":tools::definitions(access).iter().map(|t|json!({"name":t.name,"read_only":t.read_only})).collect::<Vec<_>>(),
      "planning":{"components":[{"provider":"cloudflare-d1","demand":{"max_database_mb":200,"databases":1},"used":{"databases":0}}],
      "budget_usd":0,"no_card":true,"lifetime":"recurring"},
      "note":"Limits are catalog data. Check remaining usage and the active plan. Execution requires a separate scoped change plan."}),
    )
}

type Measures = BTreeMap<String, Value>;

/// Caller-supplied billable quantities, after any applicable allowances.
/// Use one component per independent invoice line, all in the same currency.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Quote {
    unit: String,
    rate_usd: Value,
    quantity: Value,
    minimum_units: Option<Value>,
    increment: Option<Value>,
}
impl Quote {
    fn subtotal(&self) -> Result<(Decimal, Value), String> {
        if self.unit.trim().is_empty() || self.unit.len() > 64 {
            return Err("Supply a short billing unit".into());
        }
        let rate = money::amount(&self.rate_usd)?;
        let quantity = money::amount(&self.quantity)?;
        let minimum = self
            .minimum_units
            .as_ref()
            .map(money::amount)
            .transpose()?
            .unwrap_or_default();
        if rate.is_zero() || quantity.is_zero() {
            return Err("Paid quotes require positive rate and quantity".into());
        }
        let mut units = quantity.max(minimum);
        if let Some(increment) = &self.increment {
            let step = money::amount(increment)?;
            let rem = units
                .checked_rem(step)
                .ok_or("Increment must be positive")?;
            if !rem.is_zero() {
                units = units - rem + step;
            }
        }
        // Keep sums exact across 64 components. Refuse excessively precise amounts.
        let subtotal = rate.checked_mul(units).ok_or("Quote overflow")?;
        if rate.scale() + units.scale() > 15 || subtotal > Decimal::from(1_000_000_000_000u64) {
            return Err("Quote exceeds supported precision or range".into());
        }
        Ok((
            subtotal,
            json!({"unit":self.unit,"rate_usd":self.rate_usd,"quantity":self.quantity,
             "minimum_units":self.minimum_units,"increment":self.increment,"billed_units":units.to_f64(),
             "subtotal_usd":subtotal.to_f64(),"subtotal_exact":subtotal.normalize().to_string(),"source":"caller"}),
        ))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Component {
    provider: String,
    quote: Option<Quote>,
    #[serde(default)]
    demand: Measures,
    #[serde(default)]
    used: Measures,
    #[serde(default)]
    reserved: Measures,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Workload {
    components: Vec<Component>,
    budget_usd: Option<Value>,
    region: Option<String>,
    lifetime: Option<String>,
    #[serde(default)]
    no_card: bool,
    #[serde(default)]
    private_network: bool,
    #[serde(default)]
    commercial: bool,
    #[serde(default)]
    strict: bool,
    #[serde(default)]
    extras_usd: Option<Value>,
}
pub(crate) fn aggregate_meter(id: &str, key: &str) -> Option<&'static str> {
    match (id, key) {
        ("cloudflare-d1", "max_database_mb") => Some("total_storage_mb"),
        ("neon", "storage_mb") => Some("organization_storage_mb"),
        _ => None,
    }
}
pub(crate) fn pool(id: &str, k: &str) -> String {
    let owner = match (id, k) {
        ("cloudflare-workflows", "worker_requests_day") => "cloudflare",
        ("neon-object-storage", "transfer_gb_month") => "neon",
        _ => id,
    };
    format!("{owner}.{k}")
}
#[derive(Default)]
struct Pool {
    limit: u64,
    demand: Decimal,
    used: Option<Decimal>,
    reserved: Decimal,
}

pub fn plan(ctx: &Ctx, input: &Value) -> Result<Value, String> {
    let slots: Vec<_> = input["components"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter(|(_, v)| v.get("category").is_some())
        .collect();
    match slots.as_slice() {
        [] => evaluate(ctx, input),
        [(index, slot)] => compare(ctx, input, *index, slot),
        _ => Err("Compare one category at a time. Pin all other components by provider.".into()),
    }
}

// Vary one component at a time so fixed dependencies still share the same pools.
// Never transfer existing usage from one provider to a different provider.
fn compare(ctx: &Ctx, input: &Value, index: usize, slot: &Value) -> Result<Value, String> {
    let category = slot["category"].as_str().ok_or("Expected a category")?;
    if !crate::catalog::CATEGORIES
        .iter()
        .any(|(tag, _)| *tag == category)
    {
        return Err("Unknown comparison category. See categories --json".into());
    }
    let demand = slot["demand"]
        .as_object()
        .filter(|v| !v.is_empty())
        .ok_or("Comparison needs a nonempty demand map")?;
    if slot.as_object().is_none_or(|m| m.len() != 2) {
        return Err("Use only category and demand for comparisons. Pin a provider to supply usage or reservations.".into());
    }
    for n in demand.values() {
        money::amount(n)?;
    }
    let mut skipped = vec![];
    let mut ranked = vec![];
    for p in &ctx.catalog.providers {
        if !p.categories.iter().any(|c| c == category) {
            continue;
        }
        let Some(profile) = metering(ctx, &p.id) else {
            skipped.push(json!({"provider":p.id,"reason":"no structured profile"}));
            continue;
        };
        let missing = demand
            .keys()
            .filter(|k| !profile.meters.contains_key(*k))
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            skipped.push(json!({"provider":p.id,"unsupported_meters":missing}));
            continue;
        }
        let mut request = input.clone();
        request["components"][index] = json!({"provider":p.id,"demand":demand});
        let evaluation = evaluate(ctx, &request)?;
        let order = match evaluation["decision"].as_str() {
            Some("fits_declared_meters") => 0,
            Some("conditional") => 1,
            _ if evaluation["rejected"] == json!([]) => 2,
            _ => 3,
        };
        let gaps = evaluation["unknowns"].as_array().map_or(0, Vec::len);
        let rank = (
            order,
            !p.offer.is_free(),
            gaps,
            -tools::readiness(ctx, p),
            p.id.as_str(),
        );
        ranked.push((rank,json!({"provider":p.id,"decision":evaluation["decision"],"pricing":p.pricing,
            "known_subtotal_usd":evaluation["known_subtotal_usd"],"unknowns":evaluation["unknowns"],"rejected":evaluation["rejected"],"meters":evaluation["meters"]})));
    }
    ranked.sort_by_key(|(rank, _)| *rank);
    let alternatives = ranked.into_iter().map(|(_, row)| row).collect::<Vec<_>>();
    let best = alternatives.first().filter(|r| r["decision"] != "blocked");
    Ok(
        json!({"schema_version":1,"category":category,"can_apply":false,
        "decision":best.map_or(json!("blocked"),|r|r["decision"].clone()),
        "candidate":best.map(|r| &r["provider"]),"alternatives":alternatives,"skipped":skipped,
        "next_action":"Pin a candidate by provider and verify scope and actual usage. A strict budget can leave no eligible candidate."}),
    )
}

pub(crate) fn personal_only(id: &str) -> bool {
    matches!(
        id,
        "vercel" | "vercel-blob" | "vercel-sandbox" | "tailscale" | "maptiler"
    )
}

fn evaluate(ctx: &Ctx, input: &Value) -> Result<Value, String> {
    let w: Workload =
        serde_json::from_value(input.clone()).map_err(|e| format!("Invalid workload: {e}"))?;
    if w.components.is_empty() || w.components.len() > 64 {
        return Err("Supply 1 to 64 components".into());
    }
    let budget = w.budget_usd.as_ref().map(money::amount).transpose()?;
    let extras = w
        .extras_usd
        .as_ref()
        .map(money::amount)
        .transpose()?
        .unwrap_or_default();
    let lifetime = w.lifetime.as_deref().unwrap_or("recurring");
    if !matches!(lifetime, "recurring" | "ephemeral") {
        return Err("lifetime must be recurring or ephemeral".into());
    }
    let mut pools = BTreeMap::<String, Pool>::new();
    let mut blocked = BTreeSet::new();
    let mut gaps = BTreeSet::new();
    let mut components = vec![];
    let mut metered = false;
    let mut known = extras;
    for c in &w.components {
        let p = ctx.catalog.get(&c.provider)?;
        let id = p.id.as_str();
        let profile = metering(ctx, id).filter(|_| c.quote.is_none());
        let paid = c.quote.is_some() && matches!(p.offer, Offer::CheapPaid | Offer::PayAsYouGo);
        if !(paid || p.offer.is_free() || lifetime == "ephemeral" && p.offer == Offer::Ephemeral) {
            blocked.insert(format!(
                "{id}: offer {} is ineligible for {lifetime} free placement",
                p.offer
            ));
        }
        if p.offer == Offer::Ephemeral {
            gaps.insert(format!(
                "{id}: confirm preview eligibility, expiry and claim conditions"
            ));
        }
        if w.no_card && p.card_required != Some(false) {
            blocked.insert(format!("{id}: card-free eligibility unconfirmed"));
        }
        if w.private_network && !p.categories.iter().any(|t| t == "vpc") {
            gaps.insert(format!("{id}: private connectivity unverified"));
        }
        if w.commercial {
            if personal_only(id) {
                blocked.insert(format!("{id}: personal use only"));
            } else {
                gaps.insert(format!("{id}: verify commercial terms"));
            }
        }
        if p.confidence.as_deref() != Some("verified")
            || !p
                .verified
                .as_deref()
                .and_then(age_days)
                .is_some_and(|n| (0..=60).contains(&n))
        {
            gaps.insert(format!("{id}: refresh pricing evidence"));
        }
        if let Some(region) = &w.region {
            match profile {
                Some(l) if !l.regions.is_empty() => {
                    if !l.regions.contains(region) {
                        blocked.insert(format!("{id}: region outside free allowance"));
                    }
                }
                _ => {
                    gaps.insert(format!("{id}: verify deployment region {region}"));
                }
            }
        } else if profile.is_some_and(|l| !l.regions.is_empty()) {
            gaps.insert(format!("{id}: select an eligible region"));
        }
        components.push(json!({"provider":id,"pricing":p.pricing,"verified":p.verified,"caveats":p.caveats,
            "offer":p.offer,"auth_provider":ctx.catalog.auth_provider(p).map(|a|&a.id),"inventory":inventory::has_inventory(p),
            "behavior":profile.map(|l|&l.behavior)}));
        if let Some(q) = &c.quote {
            if !c.demand.is_empty() || !c.used.is_empty() || !c.reserved.is_empty() {
                return Err(
                    "Separate paid quotes from quota-based demand, usage and reservations".into(),
                );
            }
            let (subtotal, line) = q.subtotal()?;
            known = known.checked_add(subtotal).ok_or("Quote overflow")?;
            if let Some(component) = components.last_mut() {
                component["quote"] = line;
            }
            metered = true;
            gaps.insert(format!(
                "{id}: confirm quoted rate, billing units and enforceable spend bound"
            ));
            continue;
        }
        let Some(l) = profile else {
            gaps.insert(format!("{id}: no structured price profile"));
            continue;
        };
        if !matches!(l.behavior.as_str(), "stop" | "pause" | "expires") {
            metered = true;
            gaps.insert(format!(
                "{id}: check actual plan and enforce overage limits"
            ));
        }
        if c.demand.is_empty() {
            gaps.insert(format!("{id}: missing demand"));
        }
        for k in c
            .demand
            .keys()
            .chain(c.used.keys())
            .chain(c.reserved.keys())
        {
            if !l.meters.contains_key(k) {
                return Err(format!(
                    "Unknown meter {id}.{k}. See capabilities --provider {id}"
                ));
            }
        }
        for (k, limit) in &l.meters {
            let peak = k.starts_with("max_");
            let key = pool(id, k);
            let item = pools.entry(key.clone()).or_default();
            item.limit = *limit;
            let mut amount = c
                .demand
                .get(k)
                .map(money::amount)
                .transpose()?
                .unwrap_or_default();
            // Aggregate storage must include the database being proposed.
            if let Some((_, single)) = c
                .demand
                .iter()
                .find(|(source, _)| aggregate_meter(id, source) == Some(k.as_str()))
            {
                amount = amount.max(money::amount(single)?);
            }
            if id == "cloudflare-d1" && k == "max_database_mb" && !c.demand.contains_key(k) {
                gaps.insert(format!("{id}: single database size unknown"));
            }
            item.demand = if peak {
                amount.max(item.demand)
            } else {
                item.demand + amount
            };
            if peak {
                item.used = Some(Decimal::ZERO);
            }
            if let Some(v) = c.used.get(k) {
                let used = money::amount(v)?;
                if item.used.is_some_and(|u| u != used) {
                    return Err(format!("Conflicting usage for {key}"));
                }
                item.used = Some(used);
            }
            if let Some(v) = c.reserved.get(k) {
                item.reserved += money::amount(v)?
            }
        }
    }
    let mut meters = vec![];
    for (key, m) in pools {
        if m.demand.is_zero() && m.reserved.is_zero() && m.used.is_none() {
            continue;
        }
        let cap = Decimal::from(m.limit);
        let need = m.demand + m.reserved;
        let remaining = m.used.map(|used| cap - used - need);
        if need > cap || remaining.is_some_and(|r| r < Decimal::ZERO) {
            blocked.insert(format!("{key}: allowance exceeded"));
        }
        if m.used.is_none() && need > Decimal::ZERO {
            gaps.insert(format!("{key}: current consumption unknown"));
        }
        meters.push(json!({"meter":key,"limit":m.limit,"used":m.used.and_then(|n|n.to_f64()),
           "reserved":m.reserved.to_f64(),"demand":m.demand.to_f64(),"remaining_after":remaining.and_then(|n|n.to_f64())}));
    }
    if budget.is_some_and(|b| known > b) {
        blocked.insert("Quoted costs and known extras exceed budget".into());
    }
    let strict = w.strict || budget == Some(Decimal::ZERO);
    let decision = if !blocked.is_empty() || strict && !gaps.is_empty() {
        "blocked"
    } else if !gaps.is_empty() {
        "conditional"
    } else {
        "fits_declared_meters"
    };
    Ok(
        json!({"schema_version":1,"decision":decision,"can_apply":false,"components":components,
        "rejected":blocked,"unknowns":gaps,"meters":meters,"budget_usd":budget.and_then(|d|d.to_f64()),
        "known_subtotal_usd":known.to_f64(),"known_subtotal_exact":known.normalize().to_string(),"known_extras_usd":extras.to_f64(),"automatic_overage_possible":metered,
        "maximum_monthly_cost":null,"next_action":"Verify the actual plan, inventory, remaining allowances and unmodeled dependencies before preparing any change.",
        "assumptions":"Offline comparison against included quotas. Inputs cover one billing scope per product. Omitted demand is zero. Used and reserved values are caller-supplied. No account or cost guarantee."}),
    )
}

pub fn usage(ctx: &Ctx, id: &str, live: bool, scope: Option<&str>) -> Result<Value, String> {
    let p = ctx.catalog.get(id)?;
    if live && crate::lifecycle::MANAGED.contains(&p.id.as_str()) {
        let scope =
            scope.ok_or("Supply --scope with a Cloudflare account ID or Neon project ID")?;
        let used = crate::lifecycle::scoped_count(ctx, &p.id, scope)? as u64;
        let key = if p.id == "neon" {
            "branches"
        } else {
            "databases"
        };
        let limits = metering(ctx, &p.id).ok_or("No built-in profile for this provider")?;
        let limit = limits.meters.get(key).ok_or("Missing count limit")?;
        return Ok(
            json!({"schema_version":1,"provider":p.id,"scope":scope,"source":"scoped_inventory",
            "observed_at":OffsetDateTime::now_utc().unix_timestamp(),"pricing":p.pricing,
            "meters":[{"meter":key,"used":used,"catalog_limit":limit,"remaining_if_eligible":i128::from(*limit)-i128::from(used)}],
            "unknown_meters":limits.meters.keys().filter(|k|k.as_str()!=key).collect::<Vec<_>>(),
            "note":"Counts only. Plan eligibility, billing, compute, transfer and storage usage remain unverified."}),
        );
    }
    if scope.is_some() {
        return Err("Scope is supported only for live Neon and D1 usage".into());
    }
    if !live {
        return Ok(
            json!({"schema_version":1,"provider":p.id,"source":"catalog","limits":metering(ctx,&p.id),
         "observed_usage":null,"remaining":null,"pricing":p.pricing,"verified":p.verified,
         "note":"Current consumption unknown. Supply used and reserved meters in a workload, or use --live for AWS, scoped D1 or scoped Neon counts."}),
        );
    }
    if p.id != "aws" || !ctx.catalog.trusted(p) {
        return Err("Live usage supports AWS Free Tier, Neon branches and D1 databases".into());
    }
    let out = runner::capture(
        "aws",
        &[
            "freetier",
            "get-free-tier-usage",
            "--output",
            "json",
            "--no-cli-pager",
        ],
        &ctx.config.provider_env(&ctx.catalog, p),
        Duration::from_secs(45),
    );
    if out.status != runner::RunStatus::Ok || out.truncated {
        return Err(
            "AWS usage unavailable or truncated. Check AWS login and Free Tier permissions.".into(),
        );
    }
    let data: Value = serde_json::from_str(&out.stdout).map_err(|_| "Expected AWS JSON")?;
    let rows = data["freeTierUsages"]
        .as_array()
        .ok_or("Missing freeTierUsages")?;
    let mut items = vec![];
    for r in rows {
        let limit = money::amount(&r["limit"])?;
        let used = money::amount(&r["actualUsageAmount"])?;
        items.push(json!({"service":r["service"],"usage_type":r["usageType"],"region":r["region"],
         "unit":r["unit"],"limit":r["limit"],"used":r["actualUsageAmount"],"forecast":r["forecastedUsageAmount"],
         "remaining":(limit-used).to_f64()}));
    }
    Ok(
        json!({"schema_version":1,"provider":"aws","source":"GetFreeTierUsage","observed_at":OffsetDateTime::now_utc().unix_timestamp(),
       "complete":!items.is_empty() && data["nextToken"].is_null() && data["NextToken"].is_null(),"meters":items,
       "note":"Eligible offers only. Billing data may lag. Missing offers are unknown."}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_profiles_are_consistent() {
        let c = crate::catalog::Catalog::load(None).unwrap();
        for (id, l) in limits() {
            assert!(c.get(id).is_ok(), "{id}");
            assert!(l.meters.values().all(|n| *n > 0));
        }
    }
}

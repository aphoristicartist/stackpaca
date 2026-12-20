//! Decimal input and accounting. Never round to cents before comparing a budget.
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde_json::{Value, json};

pub fn parse(s: &str) -> Result<Decimal, String> {
    let d = Decimal::from_str_exact(s)
        .or_else(|_| Decimal::from_scientific(s))
        .map_err(|_| "Expected a finite non-negative decimal amount".to_string())?;
    if d.is_sign_negative() || d.scale() > 15 || d > Decimal::from(1_000_000_000_000u64) {
        Err("Amount out of range (up to 1 trillion, 15 fractional digits)".into())
    } else {
        Ok(d)
    }
}
pub fn amount(v: &Value) -> Result<Decimal, String> {
    match v {
        Value::String(s) => parse(s),
        Value::Number(n) => parse(&n.to_string()),
        _ => Err("Expected a decimal number".into()),
    }
}
pub fn estimate(
    rate: Decimal,
    hours: Decimal,
    extras: Decimal,
    available: Option<Decimal>,
) -> Result<Value, String> {
    let compute = rate.checked_mul(hours).ok_or("Cost overflow")?;
    if !rate.is_zero()
        && !hours.is_zero()
        && (rate.scale() + hours.scale() > 28 || compute.is_zero())
    {
        return Err("Cost exceeds supported precision".into());
    }
    let total = compute.checked_add(extras).ok_or("Cost overflow")?;
    let remaining = available
        .map(|b| b.checked_sub(total).ok_or("Cost overflow"))
        .transpose()?;
    Ok(
        json!({"schema_version":1,"currency":"USD","compute":compute.to_f64(),
        "extras":extras.to_f64(),"total":total.to_f64(),"total_exact":total.normalize().to_string(),
        "available":available.and_then(|d|d.to_f64()),"remaining":remaining.and_then(|d|d.to_f64()),
        "over_budget":available.map(|b|total>b),
        "note":"Estimate only. Provider charges, taxes, storage after shutdown and billing delays are not tracked or capped."}),
    )
}

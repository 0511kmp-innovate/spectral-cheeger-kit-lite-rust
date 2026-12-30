use crate::config::EPSILON_FLOOR;
use crate::errors::{domain_error, DomainError};
use crate::math_primitives::{clamp_unit, neumaier_sum};
use crate::types_model::DomainRecord;
pub fn evaluate_domain_kernel(rec: &DomainRecord) -> Result<f64, DomainError> {
    if !rec.active { return Err(domain_error("ERR_POLICY_EXPLICIT_DENY", "inactive")); }
    if !rec.primary.is_finite() || !rec.secondary.is_finite() || !rec.ceiling.is_finite() { return Err(domain_error("ERR_NON_FINITE_INPUT", "NaN")); }
    if rec.primary < 0.0 || rec.secondary < 0.0 { return Err(domain_error("ERR_NEGATIVE_MAGNITUDE", "neg")); }
    let denom = rec.ceiling.max(EPSILON_FLOOR);
    Ok(match "scientific-compute" {
        "ai-metering" => denom.min(rec.primary * 0.0015 + rec.secondary * 0.0045),
        "rag-vector" => clamp_unit(rec.primary / (rec.primary + rec.secondary).max(1e-12)),
        "billing-ledger" => (rec.primary - rec.secondary).abs().min(denom) / denom,
        "scientific-compute" => clamp_unit(neumaier_sum(&[rec.primary, rec.secondary, -rec.secondary * 0.125]) / denom),
        _ => clamp_unit((rec.primary + rec.secondary * 0.5) / denom),
    })
}

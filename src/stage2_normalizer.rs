use crate::config::EPSILON_FLOOR;
use crate::errors::{domain_error, DomainError};
use crate::math_primitives::clamp_unit;
pub fn min_max_normalize(val: f64, low: f64, high: f64) -> Result<f64, DomainError> {
    if !val.is_finite() || !low.is_finite() || !high.is_finite() { return Err(domain_error("ERR_NON_FINITE_INPUT", "NaN")); }
    Ok(clamp_unit((val - low) / (high - low).max(EPSILON_FLOOR)))
}
pub fn to_basis_points(unit_fraction: f64) -> i64 { (clamp_unit(unit_fraction) * 10000.0).round() as i64 }

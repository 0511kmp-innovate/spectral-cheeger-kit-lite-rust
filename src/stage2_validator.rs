use crate::errors::{domain_error, DomainError};
use crate::types_model::DomainRecord;
pub struct MonotonicContractValidator { last_ts: u64, max_skew_ms: u64 }
impl MonotonicContractValidator {
    pub fn new(max_skew_ms: u64) -> Self { Self { last_ts: 0, max_skew_ms } }
    pub fn validate(&mut self, rec: &DomainRecord) -> Result<(), DomainError> {
        if !rec.active { return Err(domain_error("ERR_POLICY_EXPLICIT_DENY", "inactive record")); }
        if !rec.primary.is_finite() || !rec.secondary.is_finite() || !rec.ceiling.is_finite() { return Err(domain_error("ERR_NON_FINITE_INPUT", "NaN/Inf")); }
        if rec.primary < 0.0 || rec.secondary < 0.0 || rec.ceiling <= 0.0 { return Err(domain_error("ERR_NEGATIVE_MAGNITUDE", "negative bound")); }
        if rec.timestamp_ms + self.max_skew_ms < self.last_ts { return Err(domain_error("ERR_WATERMARK_REGRESSION", "skew exceeded")); }
        if rec.timestamp_ms > self.last_ts { self.last_ts = rec.timestamp_ms; }
        Ok(())
    }
}

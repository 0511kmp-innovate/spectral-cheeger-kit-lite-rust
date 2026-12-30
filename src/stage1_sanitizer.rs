use crate::config::EPSILON_FLOOR;
use crate::errors::{domain_error, DomainError};
use crate::types_model::DomainRecord;

pub fn clean_identifier(raw: &str) -> Result<String, DomainError> {
    let out: String = raw.chars().filter(|&c| (c as u32) >= 32 && (c as u32) < 127).collect();
    let trimmed = out.trim().to_string();
    if trimmed.is_empty() { return Err(domain_error("ERR_EMPTY_IDENTIFIER", "empty after strip")); }
    if trimmed.len() > 256 { return Err(domain_error("ERR_IDENTIFIER_TOO_LONG", ">256 bytes")); }
    Ok(trimmed)
}

pub fn sanitize_record(rec: &DomainRecord) -> Result<DomainRecord, DomainError> {
    if !rec.primary.is_finite() || !rec.secondary.is_finite() || !rec.ceiling.is_finite() {
        return Err(domain_error("ERR_NON_FINITE_INPUT", "NaN/Inf scrubbed"));
    }
    if rec.primary < 0.0 || rec.secondary < 0.0 {
        return Err(domain_error("ERR_NEGATIVE_MAGNITUDE", "negative magnitude"));
    }
    Ok(DomainRecord {
        record_id: clean_identifier(&rec.record_id)?,
        primary: if rec.primary.abs() < 1e-15 { 0.0 } else { rec.primary },
        secondary: if rec.secondary.abs() < 1e-15 { 0.0 } else { rec.secondary },
        ceiling: rec.ceiling.max(EPSILON_FLOOR),
        timestamp_ms: rec.timestamp_ms,
        active: rec.active,
        tenant: clean_identifier(&rec.tenant)?,
    })
}

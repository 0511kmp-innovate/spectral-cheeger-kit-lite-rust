use std::collections::HashMap;
use crate::errors::{domain_error, DomainError};
use crate::types_model::DomainRecord;

pub fn encode_kv_record(rec: &DomainRecord) -> Result<String, DomainError> {
    if rec.record_id.trim().is_empty() { return Err(domain_error("ERR_EMPTY_IDENTIFIER", "blank id")); }
    Ok(format!("v=1|id={}|p={:.6}|s={:.6}|c={:.6}|ts={}|act={}|ten={}", rec.record_id, rec.primary, rec.secondary, rec.ceiling, rec.timestamp_ms, if rec.active { 1 } else { 0 }, rec.tenant))
}

pub fn decode_kv_record(raw: &str) -> Result<DomainRecord, DomainError> {
    if raw.is_empty() || raw.len() > 4096 { return Err(domain_error("ERR_IDENTIFIER_TOO_LONG", "invalid frame")); }
    let mut map = HashMap::new();
    for tok in raw.trim().split('|') {
        if let Some((k, v)) = tok.split_once('=') { map.insert(k.trim(), v.trim()); }
    }
    if map.get("v").copied() != Some("1") { return Err(domain_error("ERR_UNSUPPORTED_VERSION", "version != 1")); }
    let id = map.get("id").ok_or_else(|| domain_error("ERR_EMPTY_IDENTIFIER", "missing id"))?.to_string();
    let p: f64 = map.get("p").and_then(|s| s.parse().ok()).ok_or_else(|| domain_error("ERR_NON_FINITE_INPUT", "bad p"))?;
    let s: f64 = map.get("s").and_then(|v| v.parse().ok()).ok_or_else(|| domain_error("ERR_NON_FINITE_INPUT", "bad s"))?;
    let c: f64 = map.get("c").and_then(|v| v.parse().ok()).ok_or_else(|| domain_error("ERR_NON_FINITE_INPUT", "bad c"))?;
    let ts: u64 = map.get("ts").and_then(|v| v.parse().ok()).unwrap_or(0);
    Ok(DomainRecord { record_id: id, primary: p, secondary: s, ceiling: c, timestamp_ms: ts, active: map.get("act").copied() != Some("0"), tenant: map.get("ten").copied().unwrap_or("org-core").to_string() })
}

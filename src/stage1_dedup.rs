use std::collections::HashMap;
use crate::checksums::crc32c_hex;
use crate::errors::{domain_error, DomainError};

pub struct SlidingIdempotencyFilter { cap: usize, current: HashMap<String, String>, previous: HashMap<String, String>, pub duplicates_suppressed: usize }
impl SlidingIdempotencyFilter {
    pub fn new(cap: usize) -> Self { Self { cap: cap.max(2), current: HashMap::new(), previous: HashMap::new(), duplicates_suppressed: 0 } }
    pub fn accept_or_reject(&mut self, key: &str, payload: &str) -> Result<bool, DomainError> {
        if key.trim().is_empty() { return Err(domain_error("ERR_EMPTY_IDENTIFIER", "empty dedup key")); }
        let dig = crc32c_hex(payload);
        if let Some(prev) = self.current.get(key).or_else(|| self.previous.get(key)) {
            if prev != &dig { return Err(domain_error("ERR_IDEMPOTENCY_CONFLICT", "payload diverged")); }
            self.duplicates_suppressed += 1;
            return Ok(false);
        }
        if self.current.len() >= self.cap { self.previous = std::mem::take(&mut self.current); }
        self.current.insert(key.to_string(), dig);
        Ok(true)
    }
}

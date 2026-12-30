use crate::errors::{domain_error, DomainError};
pub struct TokenBucketLimiter { cap: f64, tokens: f64, rate_ms: f64, last_ms: u64 }
impl TokenBucketLimiter {
    pub fn new(cap: f64, refill_sec: f64, start_ms: u64) -> Self { Self { cap, tokens: cap, rate_ms: refill_sec / 1000.0, last_ms: start_ms } }
    pub fn consume(&mut self, cost: f64, now_ms: u64) -> Result<f64, DomainError> {
        if now_ms < self.last_ms || cost < 0.0 { return Err(domain_error("ERR_NEGATIVE_MAGNITUDE", "clock/cost error")); }
        self.tokens = (self.tokens + ((now_ms - self.last_ms) as f64) * self.rate_ms).min(self.cap);
        self.last_ms = now_ms;
        if self.tokens + 1e-12 < cost { return Err(domain_error("ERR_TOKEN_BUCKET_EMPTY", "bucket exhausted")); }
        self.tokens = (self.tokens - cost).max(0.0);
        Ok(self.tokens)
    }
}

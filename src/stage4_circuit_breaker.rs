use crate::errors::{domain_error, DomainError};
pub struct CircuitBreaker { threshold: usize, cooldown_ms: u64, pub state: &'static str, failures: usize, opened_at: u64 }
impl CircuitBreaker {
    pub fn new(threshold: usize, cooldown_ms: u64) -> Self { Self { threshold: threshold.max(1), cooldown_ms: cooldown_ms.max(1), state: "CLOSED", failures: 0, opened_at: 0 } }
    pub fn allow_request(&mut self, now_ms: u64) -> Result<bool, DomainError> {
        if self.state == "CLOSED" { return Ok(true); }
        if self.state == "OPEN" {
            if now_ms >= self.opened_at + self.cooldown_ms { self.state = "HALF_OPEN"; return Ok(true); }
            return Err(domain_error("ERR_CIRCUIT_BREAKER_OPEN", "circuit breaker open"));
        }
        Ok(true)
    }
    pub fn record_success(&mut self) { self.failures = 0; self.state = "CLOSED"; }
    pub fn record_failure(&mut self, now_ms: u64) { self.failures += 1; if self.state == "HALF_OPEN" || self.failures >= self.threshold { self.state = "OPEN"; self.opened_at = now_ms; } }
}

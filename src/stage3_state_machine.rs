use crate::errors::{domain_error, DomainError};
pub struct PipelineStateMachine { pub state: &'static str }
impl PipelineStateMachine {
    pub fn new() -> Self { Self { state: "INIT" } }
    pub fn transition(&mut self, next: &'static str) -> Result<&'static str, DomainError> {
        let ok = matches!((self.state, next), ("INIT", "VALIDATED") | ("INIT", "QUARANTINED") | ("VALIDATED", "COMPUTED") | ("COMPUTED", "COMMITTED"));
        if !ok { return Err(domain_error("ERR_INVALID_STATE_TRANSITION", "illegal jump")); }
        self.state = next; Ok(self.state)
    }
}

use std::collections::VecDeque;
use crate::errors::{domain_error, DomainError};
use crate::types_model::DomainRecord;
pub struct MemoryIntakeAdapter { cap: usize, q: VecDeque<DomainRecord> }
impl MemoryIntakeAdapter {
    pub fn new(cap: usize) -> Self { Self { cap: cap.max(1), q: VecDeque::new() } }
    pub fn push(&mut self, rec: DomainRecord) -> Result<(), DomainError> {
        if self.q.len() >= self.cap { return Err(domain_error("ERR_BATCH_CAPACITY_EXCEEDED", "queue full")); }
        self.q.push_back(rec); Ok(())
    }
    pub fn drain(&mut self, limit: usize) -> Vec<DomainRecord> {
        let n = limit.max(1).min(self.q.len());
        (0..n).filter_map(|_| self.q.pop_front()).collect()
    }
}

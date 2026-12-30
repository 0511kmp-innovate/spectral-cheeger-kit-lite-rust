use std::collections::VecDeque;
#[derive(Debug, Clone)]
pub struct QuarantinedEvent { pub record_id: String, pub error_key: String, pub attempts: u32, pub next_retry_ms: u64 }
pub struct QuarantineStore { cap: usize, items: VecDeque<QuarantinedEvent> }
impl QuarantineStore {
    pub fn new(cap: usize) -> Self { Self { cap: cap.max(1), items: VecDeque::new() } }
    pub fn push(&mut self, record_id: &str, error_key: &str, now_ms: u64, attempts: u32) {
        let delay = (250u64 << attempts.min(10)).min(30000);
        if self.items.len() >= self.cap { self.items.pop_front(); }
        self.items.push_back(QuarantinedEvent { record_id: record_id.into(), error_key: error_key.into(), attempts, next_retry_ms: now_ms + delay });
    }
    pub fn drain_eligible(&mut self, now_ms: u64) -> Vec<QuarantinedEvent> {
        let mut eligible = vec![]; let mut keep = VecDeque::new();
        while let Some(ev) = self.items.pop_front() { if ev.next_retry_ms <= now_ms { eligible.push(ev); } else { keep.push_back(ev); } }
        self.items = keep; eligible
    }
}

use crate::errors::{domain_error, DomainError};
pub struct FrameBatch { pub seq: u64, pub total_bytes: usize, pub items: Vec<String> }
pub struct BackpressureFramer { max_bytes: usize, max_items: usize, buf: Vec<String>, cur_bytes: usize, seq: u64 }
impl BackpressureFramer {
    pub fn new(max_bytes: usize, max_items: usize) -> Self { Self { max_bytes: max_bytes.max(1), max_items: max_items.max(1), buf: vec![], cur_bytes: 0, seq: 0 } }
    pub fn push(&mut self, payload: String) -> Result<Option<FrameBatch>, DomainError> {
        if payload.len() > self.max_bytes { return Err(domain_error("ERR_BATCH_CAPACITY_EXCEEDED", "item > max_bytes")); }
        let mut flushed = None;
        if !self.buf.is_empty() && (self.cur_bytes + payload.len() > self.max_bytes || self.buf.len() >= self.max_items) { flushed = self.flush(); }
        self.cur_bytes += payload.len();
        self.buf.push(payload);
        Ok(flushed)
    }
    pub fn flush(&mut self) -> Option<FrameBatch> {
        if self.buf.is_empty() { return None; }
        self.seq += 1;
        let out = FrameBatch { seq: self.seq, total_bytes: self.cur_bytes, items: std::mem::take(&mut self.buf) };
        self.cur_bytes = 0;
        Some(out)
    }
}

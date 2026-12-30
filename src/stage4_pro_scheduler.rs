use std::collections::VecDeque;
use crate::config::PARTITION_COUNT;
pub struct FairPartitionScheduler { lanes: Vec<VecDeque<String>> }
impl FairPartitionScheduler {
    pub fn new() -> Self { Self { lanes: vec![VecDeque::new(); PARTITION_COUNT.max(1)] } }
    pub fn enqueue(&mut self, shard: usize, id: String) { let idx = shard % self.lanes.len(); self.lanes[idx].push_back(id); }
}

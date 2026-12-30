use crate::checksums::chain_digest;
use crate::errors::{domain_error, DomainError};
#[derive(Debug, Clone)]
pub struct JournalBlock { pub seq: u64, pub payload: String, pub prev_hash: String, pub block_hash: String }
pub struct HashChainedJournal { cap: usize, pub blocks: Vec<JournalBlock> }
impl HashChainedJournal {
    pub fn new(cap: usize) -> Self { Self { cap: cap.max(1), blocks: vec![] } }
    pub fn append(&mut self, payload: &str) -> JournalBlock {
        let prev = self.blocks.last().map(|b| b.block_hash.clone()).unwrap_or_else(|| "0".repeat(64));
        let seq = self.blocks.last().map(|b| b.seq + 1).unwrap_or(1);
        let dig = chain_digest(&prev, &format!("{}:{}", seq, payload));
        let blk = JournalBlock { seq, payload: payload.into(), prev_hash: prev, block_hash: dig };
        if self.blocks.len() >= self.cap { self.blocks.remove(0); }
        self.blocks.push(blk.clone()); blk
    }
    pub fn verify_integrity(&self) -> Result<bool, DomainError> {
        for (i, blk) in self.blocks.iter().enumerate() {
            let exp_prev = if i > 0 { self.blocks[i - 1].block_hash.clone() } else { "0".repeat(64) };
            if blk.prev_hash != exp_prev || blk.block_hash != chain_digest(&blk.prev_hash, &format!("{}:{}", blk.seq, blk.payload)) {
                return Err(domain_error("ERR_CHECKPOINT_HASH_MISMATCH", "journal tampered"));
            }
        }
        Ok(true)
    }
}

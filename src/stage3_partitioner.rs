use crate::checksums::crc32c_u32;
use crate::config::PARTITION_COUNT;
use crate::math_primitives::jump_consistent_hash;
pub fn assign_shard(key: &str) -> i32 { jump_consistent_hash(crc32c_u32(key.as_bytes()) as u64, PARTITION_COUNT as i32) }

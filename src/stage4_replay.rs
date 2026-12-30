use crate::checksums::chain_digest;
pub fn compute_replay_digest(id: &str, primary_metric: f64, novel_metric: f64) -> String {
    chain_digest("replay-v1", &format!("{}|{:.8}|{:.8}", id, primary_metric, novel_metric))
}

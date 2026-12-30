#[derive(Debug, Clone)]
pub struct DomainRecord { pub record_id: String, pub primary: f64, pub secondary: f64, pub ceiling: f64, pub timestamp_ms: u64, pub active: bool, pub tenant: String }

impl DomainRecord {
    pub fn sample(idx: u32) -> Self {
        Self { record_id: format!("spectral-cheeger-kit-{}", idx), primary: (idx * 14 + 120) as f64, secondary: 24.0, ceiling: ((idx + 5) * 100) as f64, timestamp_ms: 1750000000000 + (idx as u64) * 1000, active: true, tenant: "org-core".to_string() }
    }
}

#[derive(Debug, Clone)]
pub struct PipelineReport { pub permanent_id: &'static str, pub edition: &'static str, pub archetype: &'static str, pub accepted: bool, pub primary_metric: f64, pub novel_metric: f64, pub digest: String, pub replay_digest: String }

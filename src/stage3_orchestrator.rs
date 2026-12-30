use crate::errors::DomainError;
use crate::stage1_dedup::SlidingIdempotencyFilter;
use crate::stage1_sanitizer::sanitize_record;
use crate::stage1_schema::{decode_kv_record, encode_kv_record};
use crate::stage2_dag::verify_acyclic_kahn;
use crate::stage2_normalizer::min_max_normalize;
use crate::stage2_policy::{DenyOverridesPolicyEngine, PolicyRule};
use crate::stage2_validator::MonotonicContractValidator;
use crate::stage3_journal::HashChainedJournal;
use crate::stage3_kernel::evaluate_domain_kernel;
use crate::stage3_novel_engine::evaluate_novel_kernel;
use crate::stage3_scoring::aggregate_weighted_score;
use crate::stage3_state_machine::PipelineStateMachine;
use crate::stage4_lru_cache::BoundedLruCache;
use crate::stage4_replay::compute_replay_digest;
use crate::types_model::{DomainRecord, PipelineReport};

pub struct PipelineOrchestrator {
    dedup: SlidingIdempotencyFilter,
    validator: MonotonicContractValidator,
    policy: DenyOverridesPolicyEngine,
    journal: HashChainedJournal,
    cache: BoundedLruCache<PipelineReport>,
}
impl PipelineOrchestrator {
    pub fn new() -> Self {
        Self {
            dedup: SlidingIdempotencyFilter::new(512),
            validator: MonotonicContractValidator::new(60000),
            policy: DenyOverridesPolicyEngine::new(vec![PolicyRule { rule_id: "allow".into(), tenant_prefix: "org-".into(), effect: "ALLOW".into(), priority: 10, expires_at_ms: 0 }]),
            journal: HashChainedJournal::new(4096),
            cache: BoundedLruCache::new(128),
        }
    }
    pub fn execute(&mut self, record: &DomainRecord) -> Result<PipelineReport, DomainError> {
        verify_acyclic_kahn(&[("s1", "s2"), ("s2", "s3"), ("s3", "s4")])?;
        let clean = sanitize_record(record)?;
        let wire = encode_kv_record(&clean)?;
        let decoded = decode_kv_record(&wire)?;
        if let Some(c) = self.cache.get(&wire) { return Ok(c); }
        self.dedup.accept_or_reject(&decoded.record_id, &wire)?;
        self.policy.authorize(&decoded.tenant, decoded.timestamp_ms)?;
        self.validator.validate(&decoded)?;
        let mut fsm = PipelineStateMachine::new();
        fsm.transition("VALIDATED")?;
        let core = evaluate_domain_kernel(&decoded)?;
        let novel = evaluate_novel_kernel(decoded.primary, decoded.secondary, 9)?;
        fsm.transition("COMPUTED")?;
        let _norm = min_max_normalize(decoded.primary, 0.0, decoded.ceiling)?;
        let _comp = aggregate_weighted_score(&[(core, 0.45), (novel, 0.35), (_norm, 0.20)]);
        let blk = self.journal.append(&format!("{}:{:.8}:{:.8}", decoded.record_id, core, novel));
        self.journal.verify_integrity()?;
        fsm.transition("COMMITTED")?;
        let rep = PipelineReport { permanent_id: "009-spectral-graph-partitioning-and-cheeger", edition: "lite", archetype: "scientific-compute", accepted: true, primary_metric: core, novel_metric: novel, digest: blk.block_hash, replay_digest: compute_replay_digest(&decoded.record_id, core, novel) };
        self.cache.put(wire, rep.clone());
        Ok(rep)
    }
}
pub fn run_full_pipeline() -> Result<PipelineReport, DomainError> { PipelineOrchestrator::new().execute(&DomainRecord::sample(9)) }

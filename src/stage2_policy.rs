use crate::errors::{domain_error, DomainError};
#[derive(Debug, Clone)]
pub struct PolicyRule { pub rule_id: String, pub tenant_prefix: String, pub effect: String, pub priority: i32, pub expires_at_ms: u64 }
pub struct DenyOverridesPolicyEngine { rules: Vec<PolicyRule> }
impl DenyOverridesPolicyEngine {
    pub fn new(mut rules: Vec<PolicyRule>) -> Self {
        rules.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| (a.effect != "DENY").cmp(&(b.effect != "DENY"))));
        Self { rules }
    }
    pub fn authorize(&self, tenant: &str, now_ms: u64) -> Result<PolicyRule, DomainError> {
        let mut matched: Option<PolicyRule> = None;
        for r in &self.rules {
            if !tenant.starts_with(&r.tenant_prefix) { continue; }
            if r.expires_at_ms > 0 && now_ms > r.expires_at_ms { return Err(domain_error("ERR_EXPIRED_CAPABILITY", "rule expired")); }
            if r.effect == "DENY" { return Err(domain_error("ERR_POLICY_EXPLICIT_DENY", "explicit deny")); }
            if r.effect == "ALLOW" && matched.is_none() { matched = Some(r.clone()); }
        }
        matched.ok_or_else(|| domain_error("ERR_POLICY_EXPLICIT_DENY", "default deny"))
    }
}

use crate::types_model::DomainRecord;
pub fn build_golden_vectors() -> Vec<DomainRecord> {
    vec![DomainRecord::sample(9)]
}

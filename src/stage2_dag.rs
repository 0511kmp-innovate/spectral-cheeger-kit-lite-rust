use std::collections::{BTreeMap, BTreeSet, VecDeque};
use crate::errors::{domain_error, DomainError};
pub fn verify_acyclic_kahn(edges: &[(&str, &str)]) -> Result<Vec<String>, DomainError> {
    let mut nodes = BTreeSet::new();
    let mut adj: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut indeg: BTreeMap<String, usize> = BTreeMap::new();
    for &(u, v) in edges {
        nodes.insert(u.to_string()); nodes.insert(v.to_string());
        adj.entry(u.to_string()).or_default().push(v.to_string());
        adj.entry(v.to_string()).or_default();
        *indeg.entry(v.to_string()).or_insert(0) += 1;
        indeg.entry(u.to_string()).or_insert(0);
    }
    let mut q: VecDeque<String> = nodes.iter().filter(|n| indeg.get(*n).copied().unwrap_or(0) == 0).cloned().collect();
    let mut order = Vec::with_capacity(nodes.len());
    while let Some(u) = q.pop_front() {
        order.push(u.clone());
        if let Some(nexts) = adj.get(&u) {
            let mut sorted = nexts.clone(); sorted.sort();
            for v in sorted {
                let d = indeg.get_mut(&v).unwrap(); *d -= 1;
                if *d == 0 { q.push_back(v); }
            }
        }
    }
    if order.len() != nodes.len() { return Err(domain_error("ERR_DAG_CYCLE_DETECTED", "cycle in DAG")); }
    Ok(order)
}

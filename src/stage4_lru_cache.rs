use std::collections::{HashMap, VecDeque};
pub struct BoundedLruCache<V> { cap: usize, order: VecDeque<String>, map: HashMap<String, V>, pub hits: usize, pub misses: usize, pub evictions: usize }
impl<V: Clone> BoundedLruCache<V> {
    pub fn new(cap: usize) -> Self { Self { cap: cap.max(1), order: VecDeque::new(), map: HashMap::new(), hits: 0, misses: 0, evictions: 0 } }
    pub fn get(&mut self, k: &str) -> Option<V> {
        if let Some(v) = self.map.get(k).cloned() { self.order.retain(|x| x != k); self.order.push_back(k.into()); self.hits += 1; Some(v) }
        else { self.misses += 1; None }
    }
    pub fn put(&mut self, k: String, v: V) {
        if self.map.contains_key(&k) { self.order.retain(|x| x != &k); }
        else if self.map.len() >= self.cap { if let Some(old) = self.order.pop_front() { self.map.remove(&old); self.evictions += 1; } }
        self.order.push_back(k.clone()); self.map.insert(k, v);
    }
}

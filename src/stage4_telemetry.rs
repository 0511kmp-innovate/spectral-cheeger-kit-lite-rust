pub struct FixedHdrHistogram { counts: [usize; 13], pub total: usize }
impl FixedHdrHistogram {
    pub const BOUNDS: [i32; 12] = [10, 25, 50, 100, 250, 500, 1000, 2500, 5000, 10000, 50000, 250000];
    pub fn new() -> Self { Self { counts: [0; 13], total: 0 } }
    pub fn record_us(&mut self, us: f64) {
        let idx = Self::BOUNDS.iter().position(|&b| us <= b as f64).unwrap_or(12);
        self.counts[idx] += 1; self.total += 1;
    }
}

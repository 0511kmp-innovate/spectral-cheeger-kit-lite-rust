pub struct SlidingWindowTracker { pub ewma: f64, initialized: bool, alpha: f64 }
impl SlidingWindowTracker {
    pub fn new(alpha: f64) -> Self { Self { ewma: 0.0, initialized: false, alpha: alpha.clamp(0.01, 1.0) } }
    pub fn record(&mut self, val: f64) -> f64 {
        self.ewma = if !self.initialized { self.initialized = true; val } else { self.alpha * val + (1.0 - self.alpha) * self.ewma };
        self.ewma
    }
}

pub fn clamp_unit(val: f64) -> f64 { if !val.is_finite() || val < 0.0 { 0.0 } else if val > 1.0 { 1.0 } else { val } }

pub fn neumaier_sum(values: &[f64]) -> f64 {
    let mut total = 0.0;
    let mut comp = 0.0;
    for &x in values {
        if !x.is_finite() { continue; }
        let t = total + x;
        if total.abs() >= x.abs() { comp += (total - t) + x; } else { comp += (x - t) + total; }
        total = t;
    }
    total + comp
}

pub fn stable_splitmix64(state: u64) -> u64 {
    let mut z = state.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

pub fn jump_consistent_hash(key: u64, num_buckets: i32) -> i32 {
    let buckets = num_buckets.max(1) as i64;
    let mut b: i64 = -1;
    let mut j: i64 = 0;
    let mut k = key;
    while j < buckets {
        b = j;
        k = k.wrapping_mul(2862933555777941757).wrapping_add(1);
        j = ((b + 1) as f64 * (2147483648.0 / (((k >> 33) + 1) as f64))) as i64;
    }
    b as i32
}

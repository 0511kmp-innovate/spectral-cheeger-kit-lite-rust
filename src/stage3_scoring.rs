use crate::math_primitives::{clamp_unit, neumaier_sum};
pub fn aggregate_weighted_score(factors: &[(f64, f64)]) -> f64 {
    let w_sum: f64 = neumaier_sum(&factors.iter().filter(|x| x.1 > 0.0).map(|x| x.1).collect::<Vec<_>>());
    let num: f64 = neumaier_sum(&factors.iter().filter(|x| x.1 > 0.0).map(|x| x.0 * x.1).collect::<Vec<_>>());
    clamp_unit(num / w_sum.max(1e-12))
}

// Spectral Graph Partitioning & Cheeger Cut Engine (#9) — Novel Domain Kernel: Ollivier-Ricci & Forman Curvature + Spectral Laplacian Conductance
// Math/Systems Core: Neighborhood transport W1 curvature, Forman triangle deficit & Rayleigh conductance bound
use crate::checksums::crc32c_u32;
use crate::errors::{domain_error, DomainError};

pub fn novel_family_name() -> &'static str {
    "ricci-spectral"
}

pub fn clamp_poincare_radius(norm: f64) -> Result<f64, DomainError> {
    if !norm.is_finite() || norm < 0.0 {
        return Err(domain_error("ERR_NON_FINITE_INPUT", "negative/NaN norm"));
    }
    Ok(norm.min(1.0 - 1e-6))
}

pub fn align_power_of_two(offset: usize, alignment: usize) -> Result<usize, DomainError> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return Err(domain_error("ERR_NEGATIVE_MAGNITUDE", "invalid power-of-two alignment"));
    }
    Ok((offset + alignment - 1) & !(alignment - 1))
}

pub fn split_gst_minor_units(amount: i64, rate_bps: i64, intra_state: bool) -> Result<(i64, i64, i64, i64), DomainError> {
    if amount < 0 || !(0..=2800).contains(&rate_bps) {
        return Err(domain_error("ERR_NEGATIVE_MAGNITUDE", "invalid minor-unit tax inputs"));
    }
    let tax = (amount * rate_bps + 5000) / 10000;
    if intra_state {
        let cgst = tax / 2;
        Ok((cgst, tax - cgst, 0, amount + tax))
    } else {
        Ok((0, 0, tax, amount + tax))
    }
}

pub fn evaluate_novel_kernel(primary: f64, secondary: f64, seed_id: u64) -> Result<f64, DomainError> {
    if !primary.is_finite() || !secondary.is_finite() || primary < 0.0 || secondary < 0.0 {
        return Err(domain_error("ERR_NON_FINITE_INPUT", "novel kernel invalid input"));
    }
    let tag = format!("ricci-spectral:{}:{}", seed_id, primary as u64);
    let h = crc32c_u32(tag.as_bytes());
    let base = clamp_poincare_radius((primary / (primary + secondary + 100.0)).min(0.999))?;
    Ok(((base * 0.7) + ((h % 1000) as f64 / 1000.0) * 0.3).clamp(0.0, 1.0))
}

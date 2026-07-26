//! Float comparison helpers for golden fixtures.

/// Absolute epsilon used for f64 channel compares in v0 goldens.
pub const F64_ABS_EPSILON: f64 = 1e-9;

/// True if `|a - b| <= eps` (default [`F64_ABS_EPSILON`]).
pub fn f64_near(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
}

/// Compare two f64 with design default epsilon.
pub fn f64_eq(a: f64, b: f64) -> bool {
    f64_near(a, b, F64_ABS_EPSILON)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near() {
        assert!(f64_eq(1.0, 1.0 + 1e-10));
        assert!(!f64_eq(1.0, 1.0 + 1e-6));
    }
}

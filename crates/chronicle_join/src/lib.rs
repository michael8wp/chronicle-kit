//! Thin join between identity mint and body runtime.
//!
//! `spawn(Profile) → BodyState + ActionAllowList`; food id → pure numeric actions.
//! See workspace design: mint → spawn → apply → tick.

#![deny(missing_docs)]

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Placeholder until PR7–PR8.
pub fn scaffold_ok() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_compiles() {
        assert!(scaffold_ok());
        // Ensure path deps resolve
        assert!(era_skills::scaffold_ok());
        assert!(vital_graph::scaffold_ok());
    }
}

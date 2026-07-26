//! Runtime multi-channel body balances (health, stamina, hunger, thirst, fatigue).
//!
//! Pure numeric `Action` apply + passive `tick`. No content IDs, no physics branding.
//! See workspace `CLAIMS.md`.

#![deny(missing_docs)]

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Placeholder until PR6 (vitals apply/tick).
pub fn scaffold_ok() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_compiles() {
        assert!(scaffold_ok());
    }
}

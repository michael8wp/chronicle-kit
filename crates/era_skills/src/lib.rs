//! Historical capability graph and character identity mint.
//!
//! v0: load content pack, validate, browse, `mint(era, seed, constraints) → Profile`.
//! No game-engine bindings. See workspace `CLAIMS.md` and design doc.

#![deny(missing_docs)]

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Placeholder until PR4–PR5.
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

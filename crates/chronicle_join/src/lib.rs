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
        assert!(vital_graph::scaffold_ok());
        // era_skills content loads for integration smoke
        let dir = era_skills::workspace_data_dir();
        let pack = era_skills::ContentPack::load_dir(&dir).expect("content pack");
        assert_eq!(pack.skill_count(), 9);
    }
}

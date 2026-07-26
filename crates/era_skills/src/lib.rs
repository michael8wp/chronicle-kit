//! Historical capability graph and character identity mint.
//!
//! v0: load content pack, validate, browse; mint lands in a later PR.
//! No game-engine bindings. See workspace `CLAIMS.md` and design doc.

#![deny(missing_docs)]

mod content;
mod error;
mod graph;
mod types;

pub use content::{workspace_data_dir, ContentPack};
pub use error::ContentError;
pub use types::{
    ContentProvenance, EraRecord, OccupationRecord, PackMeta, Progression, SimulationHints,
    SkillRecord,
};

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

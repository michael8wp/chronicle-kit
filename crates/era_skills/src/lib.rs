//! Historical capability graph and character identity mint.
//!
//! Load content pack, validate, browse, and [`mint`] deterministic profiles.
//! No game-engine bindings. See workspace `CLAIMS.md` and design doc.

#![deny(missing_docs)]

mod content;
mod error;
mod graph;
mod mint;
mod types;

pub use content::{workspace_data_dir, ContentPack};
pub use error::{ContentError, MintError};
pub use mint::mint;
pub use types::{
    ContentProvenance, EraRecord, MintConstraints, OccupationRecord, PackMeta, Profile,
    ProfileProvenance, Progression, Rank, SimulationHints, SkillRecord,
};

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

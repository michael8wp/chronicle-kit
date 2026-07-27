//! Historical capability graph and character identity mint.
//!
//! Load content pack, validate, browse, and [`mint`] / [`mint_with_heritage`]
//! deterministic profiles. Optional submerged [`Heritage`] bias, skill
//! [`practice_skill`] growth, and [`atrophy_unused_skills`] decay.
//! No game-engine bindings. See workspace `CLAIMS.md` and design doc.

#![deny(missing_docs)]

mod atrophy;
mod content;
mod error;
mod graph;
mod growth;
mod heritage;
mod mint;
mod types;

pub use atrophy::{
    atrophy_population, atrophy_unused_skills, record_skill_use, AtrophyConfig, AtrophyEvent,
    DEFAULT_ATROPHY_IDLE_TICKS,
};
pub use growth::{
    apply_skill_growth, practice_population, practice_skill, GrowthConfig, GrowthEvent,
    DEFAULT_USES_PER_PROMOTION,
};
pub use content::{workspace_data_dir, ContentPack};
pub use error::{ContentError, MintError};
pub use heritage::{
    affinity_from_rank, blend_heritage, derive_heritage, simulate_lineage,
    DEFAULT_RETAIN_PROBABILITY,
};
pub use mint::{mint, mint_with_heritage};
pub use types::{
    ContentProvenance, EraRecord, Heritage, HeritageProvenance, MintConstraints, OccupationRecord,
    PackMeta, Profile, ProfileProvenance, Progression, Rank, SimulationHints, SkillRecord,
};

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

//! Historical capability graph and character identity mint.
//!
//! Load content pack, validate, browse, and [`mint`] / [`mint_with_heritage`]
//! deterministic profiles. Optional unassigned (blank) mint, [`learn_skill`]
//! from mentors on a tech path, submerged [`Heritage`] bias, skill
//! [`practice_skill`] growth, and [`atrophy_unused_skills`] decay.
//! No game-engine bindings. See workspace `CLAIMS.md` and design doc.

#![deny(missing_docs)]

mod atrophy;
mod career;
mod content;
mod error;
mod graph;
mod growth;
mod heritage;
mod learn;
mod mint;
mod passport;
mod residency;
mod types;

pub use atrophy::{
    atrophy_population, atrophy_unused_skills, record_skill_use, AtrophyConfig, AtrophyEvent,
    DEFAULT_ATROPHY_IDLE_TICKS,
};
pub use career::{
    advance_occupation, can_advance_occupation, can_enter_apprentice, eligible_occupations,
    enter_apprentice, leave_occupation, missing_context_tech, missing_skills, CareerError,
    CAREER_MIN_RANK,
};
pub use residency::{
    ensure_present_traveler, present_in, residency_counts, residency_display_rows, residents_of,
    travelers_in,
};
pub use content::{workspace_data_dir, ContentPack};
pub use error::{ContentError, LearnError, MintError};
pub use growth::{
    apply_skill_growth, practice_population, practice_skill, GrowthConfig, GrowthEvent,
    DEFAULT_USES_PER_PROMOTION,
};
pub use heritage::{
    affinity_from_rank, blend_heritage, derive_heritage, simulate_lineage,
    DEFAULT_RETAIN_PROBABILITY,
};
pub use learn::{
    best_mentor_for_path, best_mentor_overlap_by_tech, can_learn_skill, learn_from_mentor_pass,
    learn_skill, mentor_knows, mentor_path_overlap, missing_on_path, next_learnable_on_path,
    rank_mentors_for_path, skills_unlocking_tech, tech_skill_path, techs_below_majority,
    techs_not_unlocked_by, LearnConfig, MentorPolicy,
};
pub use mint::{
    mint, mint_arrival, mint_arrival_with_heritage, mint_background, mint_background_weighted,
    mint_with_heritage, mint_with_heritage_and_weights,
};
pub use passport::{
    export_passport, import_passport, passport_from_json, passport_round_trip, passport_to_json,
    Passport, PassportError, PASSPORT_SCHEMA_VERSION,
};
pub use types::{
    CommunityMembership, ContentProvenance, CurrencyMeta, EraEconomy, EraRecord, EraTransition,
    Heritage, HeritageProvenance, MintConstraints, OccupationRecord, OccupationStage,
    OccupationTarget, PackMeta, Profile, ProfileProvenance, Progression, Rank, ResidencyStatus,
    SimulationHints, SkillRecord, UNASSIGNED_OCCUPATION,
};

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

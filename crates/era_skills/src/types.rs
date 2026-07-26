//! Content record types (identity SoR).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Skill progression prose.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Progression {
    /// Basic mastery description.
    pub basic: String,
    /// Intermediate mastery description.
    pub intermediate: String,
    /// Advanced mastery description.
    pub advanced: String,
}

/// Optional simulation hints (not used by mint v0 beyond storage).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SimulationHints {
    /// Relative food yield bonus if used by a host sim.
    #[serde(default)]
    pub food_yield_bonus: Option<f64>,
    /// Soft weight hint for content authors.
    #[serde(default)]
    pub assign_weight_hint: Option<f64>,
}

/// Provenance metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ContentProvenance {
    /// Free-text source note.
    #[serde(default)]
    pub source: Option<String>,
    /// Optional historical site names.
    #[serde(default)]
    pub historical_sites: Option<Vec<String>>,
}

/// A skill node in the capability graph.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SkillRecord {
    /// Stable id (`skill_*`).
    pub id: String,
    /// Display name.
    pub name: String,
    /// Era code (e.g. `NEO`).
    pub era: String,
    /// Closed category enum as string (validated by content schema).
    pub category: String,
    /// Educational description.
    pub description: String,
    /// Prerequisite skill ids.
    pub prerequisites: Vec<String>,
    /// Related skill ids (not used by mint v0).
    pub interlinks: Vec<String>,
    /// Rank progression prose.
    pub progression: Progression,
    /// Optional biome tags.
    #[serde(default)]
    pub biome_tags: Vec<String>,
    /// Optional simulation hints.
    #[serde(default)]
    pub simulation: Option<SimulationHints>,
    /// Optional provenance.
    #[serde(default)]
    pub provenance: Option<ContentProvenance>,
}

/// An occupation / job that references skills.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OccupationRecord {
    /// Stable id (`job_*`).
    pub id: String,
    /// Era code.
    pub era: String,
    /// Display name.
    pub name: String,
    /// Direct skill ids (non-empty).
    pub skill_ids: Vec<String>,
    /// Short historical framing.
    pub historical: String,
    /// Tags (laborer, food, …).
    pub tags: Vec<String>,
    /// Optional category metadata.
    #[serde(default)]
    pub category_code: Option<String>,
    /// Optional subcategory metadata.
    #[serde(default)]
    pub subcategory_code: Option<String>,
}

/// An era entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EraRecord {
    /// Era id (`NEO`, …).
    pub id: String,
    /// Display name.
    pub name: String,
    /// Description.
    pub description: String,
    /// Default body template id for spawn (join crate).
    pub default_body_template: String,
}

/// Pack-level metadata from `pack.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackMeta {
    /// Semver content version.
    pub content_version: String,
}

/// Skill rank on a minted profile (v0: always Basic).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Rank {
    /// Entry mastery.
    Basic,
    /// Mid mastery (unused by mint v0 rolls).
    Intermediate,
    /// High mastery (unused by mint v0 rolls).
    Advanced,
}

/// Provenance of a minted profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfileProvenance {
    /// Always `"mint"` in v0.
    pub kind: String,
    /// ISO-8601 optional; goldens use `None`.
    pub minted_at: Option<String>,
    /// Pack content_version at mint time.
    pub content_version: String,
}

/// Constraints applied when minting a profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct MintConstraints {
    /// Force a specific occupation id if set.
    pub occupation_id: Option<String>,
    /// Must appear on occupation's **direct** `skill_ids` (not prereq-only).
    #[serde(default)]
    pub required_skill_ids: Vec<String>,
    /// Must not appear on direct skill_ids pre-pick, nor full closure post-pick.
    #[serde(default)]
    pub forbidden_skill_ids: Vec<String>,
    /// Reserved; unused by mint v0.
    #[serde(default)]
    pub biome_tag: Option<String>,
    /// Reserved; unused by mint v0.
    #[serde(default)]
    pub max_skills: Option<usize>,
}

/// Minted character identity sheet.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    /// Era id.
    pub era_id: String,
    /// Chosen occupation id.
    pub occupation_id: String,
    /// Skill closure sorted ascending by id.
    pub skill_ids: Vec<String>,
    /// Rank per skill (v0: all Basic).
    pub skill_ranks: BTreeMap<String, Rank>,
    /// Occupation tags sorted unique ascending.
    pub tags: Vec<String>,
    /// Seed used for mint RNG.
    pub seed: u64,
    /// Pack content version.
    pub content_version: String,
    /// Provenance block.
    pub provenance: ProfileProvenance,
}

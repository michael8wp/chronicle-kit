//! Content record types (identity SoR).

use serde::{Deserialize, Serialize};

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

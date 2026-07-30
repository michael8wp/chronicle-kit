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

/// Optional simulation hints.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SimulationHints {
    /// Relative food yield bonus if used by a host sim.
    #[serde(default)]
    pub food_yield_bonus: Option<f64>,
    /// Weight for mint interlink-extra sampling (default 0.1 if absent).
    #[serde(default)]
    pub assign_weight_hint: Option<f64>,
    /// Tech flags this skill counts as “having” for population context derive
    /// and personal frontier tech checks (e.g. `tech_bronze`).
    #[serde(default)]
    pub unlocks_tech: Vec<String>,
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
    /// Related skill ids (mint may sample as extras from the core package).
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
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OccupationRecord {
    /// Stable id (`job_*`).
    pub id: String,
    /// Era code.
    pub era: String,
    /// Display name.
    pub name: String,
    /// Full package: skills required for [`OccupationStage::Qualified`] (non-empty).
    /// Also used as the mint occupation core (prereq-closed).
    pub skill_ids: Vec<String>,
    /// Core subset for [`OccupationStage::Apprentice`] entry.
    /// Empty → default to the first id in [`Self::skill_ids`] only.
    #[serde(default)]
    pub apprentice_skill_ids: Vec<String>,
    /// Context tech flags that must be on the majority floor to hold this job.
    #[serde(default)]
    pub requires_context_tech: Vec<String>,
    /// Item classes this job typically uses or produces (`grain`, `bronze_spear`, …).
    #[serde(default)]
    pub typical_item_classes: Vec<String>,
    /// Optional generative resource affinities (`res_*` → relative preference ≥ 0).
    ///
    /// Empty map → place-neutral weight 1.0 when computing occupation influence.
    /// Affinity keys are closed-world against the resource pack (content CI).
    #[serde(default)]
    pub resource_affinity: BTreeMap<String, f64>,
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

impl OccupationRecord {
    /// Skills required to enter as apprentice (content or first full skill).
    pub fn apprentice_package(&self) -> Vec<&str> {
        if !self.apprentice_skill_ids.is_empty() {
            return self
                .apprentice_skill_ids
                .iter()
                .map(|s| s.as_str())
                .collect();
        }
        self.skill_ids
            .first()
            .map(|s| vec![s.as_str()])
            .unwrap_or_default()
    }

    /// Skills required for full / journeyman title.
    pub fn qualified_package(&self) -> &[String] {
        &self.skill_ids
    }
}

/// Career stage on a living [`Profile`].
///
/// Host may display `Qualified` as “journeyman” or the occupation title.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Default)]
#[serde(rename_all = "snake_case")]
pub enum OccupationStage {
    /// No job title (blank arrival or left a role).
    #[default]
    Unassigned,
    /// Core subset met; still training toward full package.
    Apprentice,
    /// Full min skill package met (journeyman / titled).
    Qualified,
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
    /// Labor / population ideals and era-transition gates.
    #[serde(default)]
    pub economy: Option<EraEconomy>,
}

/// Per-era healthy-economy ideals and optional transition requirements.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct EraEconomy {
    /// Soft minimum population for a “viable” settlement sample.
    #[serde(default)]
    pub min_population: u32,
    /// Comfortable population target (host guidance).
    #[serde(default)]
    pub recommended_population: u32,
    /// Desired filled roles (by occupation id and/or tag).
    #[serde(default)]
    pub occupation_targets: Vec<OccupationTarget>,
    /// Gates to leave this era toward `transition.next_era`.
    #[serde(default)]
    pub transition: Option<EraTransition>,
}

/// Count of profiles matching an occupation id and/or tag at a min stage.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OccupationTarget {
    /// Exact job id (`job_*`), optional if `tag` is set.
    #[serde(default)]
    pub occupation_id: Option<String>,
    /// Match any profile whose tags contain this string.
    #[serde(default)]
    pub tag: Option<String>,
    /// How many matching profiles are required.
    pub min_count: u32,
    /// Minimum career stage (default apprentice).
    #[serde(default = "default_min_stage")]
    pub min_stage: OccupationStage,
}

fn default_min_stage() -> OccupationStage {
    OccupationStage::Apprentice
}

/// Requirements to treat a society as ready for the next era.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct EraTransition {
    /// Next era id (content may not exist yet — still a gate label).
    pub next_era: String,
    /// Minimum sample population.
    #[serde(default)]
    pub min_population: u32,
    /// Required filled roles.
    #[serde(default)]
    pub required_occupations: Vec<OccupationTarget>,
    /// Majority-floor tech flags that must already be in context.
    #[serde(default)]
    pub required_context_tech: Vec<String>,
    /// Optional resource stock floors (`res_*` → count).
    #[serde(default)]
    pub min_resources: BTreeMap<String, u64>,
}

/// Pack-level metadata from `pack.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackMeta {
    /// Semver content version.
    pub content_version: String,
    /// Default abstract currency (hosts may ignore or re-skin).
    #[serde(default)]
    pub default_currency: Option<CurrencyMeta>,
}

/// Default currency unit metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CurrencyMeta {
    /// Stable id (`currency_*`).
    pub id: String,
    /// Display name.
    pub name: String,
    /// Optional prose.
    #[serde(default)]
    pub description: Option<String>,
}

/// Skill rank on a minted profile (mint rolls basic / intermediate / advanced).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Rank {
    /// Entry mastery.
    Basic,
    /// Mid mastery.
    Intermediate,
    /// High mastery.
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
    /// Mint with **no occupation** and an empty skill sheet (blank arrival).
    ///
    /// Ignores occupation pick / interlink extras. Learner fills skills via
    /// [`crate::learn::learn_skill`] (often with a mentor on a tech path).
    /// Incompatible with a forced `occupation_id`.
    #[serde(default)]
    pub unassigned: bool,
    /// Must appear on occupation's **direct** `skill_ids` (not prereq-only).
    /// For unassigned mint, ignored (sheet starts empty).
    #[serde(default)]
    pub required_skill_ids: Vec<String>,
    /// Must not appear on direct skill_ids pre-pick, nor full closure (core or extras).
    #[serde(default)]
    pub forbidden_skill_ids: Vec<String>,
    /// Reserved; unused by mint (biome filtering not implemented).
    #[serde(default)]
    pub biome_tag: Option<String>,
    /// Soft cap: limits how many interlink extras may be attempted
    /// (`room = max_skills.saturating_sub(core.len())`). Core package is never trimmed.
    #[serde(default)]
    pub max_skills: Option<usize>,
}

/// Provenance for a [`Heritage`] bias (not shown to players by the library).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct HeritageProvenance {
    /// Parent mint seeds that contributed (oldest first).
    #[serde(default)]
    pub parent_seeds: Vec<u64>,
    /// How many simulated generations produced this bias.
    #[serde(default)]
    pub generations_simulated: u32,
    /// Optional host lineage id.
    #[serde(default)]
    pub lineage_id: Option<String>,
}

/// Compact lineage bias applied **on top of** normal mint (submerged; not a player meter).
///
/// Does **not** copy a parent's full skill list. Tilts interlink extras, optional rank
/// floors, and soft occupation tag preference. See design heritage section.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Heritage {
    /// Multiplies interlink-extra pick weight:
    /// `weight' = weight * (1 + affinity * strength)` for skills in this map.
    #[serde(default)]
    pub interlink_affinity: BTreeMap<String, f64>,
    /// If a skill ends up on the profile, rank is at least this (after the roll).
    #[serde(default)]
    pub rank_floor: BTreeMap<String, Rank>,
    /// Soft weight on occupation tags during occupation pick.
    #[serde(default)]
    pub tag_bias: BTreeMap<String, f64>,
    /// How strongly bias applies; clamped to \[0, 1\] at mint time.
    /// `0` = orphan path (pure mint); `1` = full available bias.
    #[serde(default)]
    pub inherit_strength: f64,
    /// Where the bias came from.
    #[serde(default)]
    pub provenance: HeritageProvenance,
}

impl Heritage {
    /// Empty heritage (same as mint without heritage).
    pub fn empty() -> Self {
        Self::default()
    }

    /// Effective strength clamped to \[0, 1\]; non-finite → 0.
    pub fn strength_clamped(&self) -> f64 {
        let s = self.inherit_strength;
        if !s.is_finite() {
            return 0.0;
        }
        s.clamp(0.0, 1.0)
    }

    /// True when strength is 0 or all bias maps are empty.
    pub fn is_inert(&self) -> bool {
        self.strength_clamped() == 0.0
            || (self.interlink_affinity.is_empty()
                && self.rank_floor.is_empty()
                && self.tag_bias.is_empty())
    }
}

/// Empty `occupation_id` means unassigned (no job package at mint).
pub const UNASSIGNED_OCCUPATION: &str = "";

/// Standing in a named community (village, ward, caravan, cell, …).
///
/// Kit-tracked for density / context derive and optional host UI ("Resident" / "Traveler").
/// Portable across hosts as abstract ids; host maps `community_id` to place assets.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Default)]
#[serde(rename_all = "snake_case")]
pub enum ResidencyStatus {
    /// Present but not counted toward local majority floor by default.
    #[default]
    Traveler,
    /// Counts toward community density and context tech floor.
    Resident,
}

impl ResidencyStatus {
    /// Short UI label hosts may show as-is or re-skin.
    pub fn display_label(self) -> &'static str {
        match self {
            ResidencyStatus::Traveler => "Traveler",
            ResidencyStatus::Resident => "Resident",
        }
    }
}

/// Membership record for one community.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommunityMembership {
    /// Host-stable place id (`village_ashford`, `shard3_ward_7`, …).
    pub community_id: String,
    /// Resident vs traveler.
    pub status: ResidencyStatus,
    /// Host clock when first joined this community (optional).
    #[serde(default)]
    pub joined_tick: Option<u64>,
    /// Host clock when promoted to resident (optional).
    #[serde(default)]
    pub resident_since_tick: Option<u64>,
}

impl CommunityMembership {
    /// New traveler membership at `tick`.
    pub fn traveler(community_id: impl Into<String>, tick: Option<u64>) -> Self {
        Self {
            community_id: community_id.into(),
            status: ResidencyStatus::Traveler,
            joined_tick: tick,
            resident_since_tick: None,
        }
    }

    /// New resident membership at `tick`.
    pub fn resident(community_id: impl Into<String>, tick: Option<u64>) -> Self {
        Self {
            community_id: community_id.into(),
            status: ResidencyStatus::Resident,
            joined_tick: tick,
            resident_since_tick: tick,
        }
    }

    /// Optional host display string, e.g. `"Resident · village_ashford"`.
    pub fn display_line(&self) -> String {
        format!("{} · {}", self.status.display_label(), self.community_id)
    }
}

/// Minted / living character identity sheet.
///
/// **Portable core** for cross-host / future lobby play: skills, ranks, occupation
/// stage, heritage bias inputs, community memberships, content_version.
/// Host brand (meshes, dialogue, prices) is never stored here.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    /// Era id (content lens at mint; not a global world unlock).
    pub era_id: String,
    /// Chosen occupation id, or empty ([`UNASSIGNED_OCCUPATION`]) if unassigned.
    pub occupation_id: String,
    /// Career stage for [`Self::occupation_id`].
    #[serde(default)]
    pub occupation_stage: OccupationStage,
    /// Core package + optional interlink extras (and their prereqs), sorted by id.
    /// May grow via [`crate::learn::learn_skill`] after mint.
    pub skill_ids: Vec<String>,
    /// Rank per skill (rolled at mint; may demote via atrophy or promote via growth).
    pub skill_ranks: BTreeMap<String, Rank>,
    /// Last practice tick per skill id (host clock). Missing → treated as 0 at atrophy.
    /// Updated by [`crate::atrophy::record_skill_use`] / [`crate::growth::practice_skill`].
    #[serde(default)]
    pub skill_last_used: BTreeMap<String, u64>,
    /// Practice uses toward the next rank (reset on promote / demote / drop).
    /// Updated by [`crate::growth::practice_skill`].
    #[serde(default)]
    pub skill_practice: BTreeMap<String, u32>,
    /// Occupation tags sorted unique ascending.
    pub tags: Vec<String>,
    /// Memberships by `community_id` (traveler/resident). Kit-tracked; host displays.
    #[serde(default)]
    pub community_memberships: BTreeMap<String, CommunityMembership>,
    /// Where the agent is “present” right now for UI / default density sample.
    #[serde(default)]
    pub active_community_id: Option<String>,
    /// Seed used for mint RNG.
    pub seed: u64,
    /// Pack content version at mint time.
    pub content_version: String,
    /// Provenance block.
    pub provenance: ProfileProvenance,
}

impl Profile {
    /// True when no job title is held (empty occupation or unassigned stage).
    pub fn is_unassigned(&self) -> bool {
        self.occupation_id.is_empty()
            || self.occupation_id == UNASSIGNED_OCCUPATION
            || self.occupation_stage == OccupationStage::Unassigned
    }

    /// True when profile holds at least `min_rank` in `skill_id`.
    pub fn has_skill_at(&self, skill_id: &str, min_rank: Rank) -> bool {
        self.skill_ranks
            .get(skill_id)
            .copied()
            .map(|r| r >= min_rank)
            .unwrap_or(false)
    }

    /// Membership for a community, if any.
    pub fn membership(&self, community_id: &str) -> Option<&CommunityMembership> {
        self.community_memberships.get(community_id)
    }

    /// Residency in `community_id` (None if not a member).
    pub fn residency_in(&self, community_id: &str) -> Option<ResidencyStatus> {
        self.membership(community_id).map(|m| m.status)
    }

    /// True if resident of `community_id`.
    pub fn is_resident_of(&self, community_id: &str) -> bool {
        self.residency_in(community_id) == Some(ResidencyStatus::Resident)
    }

    /// True if traveler (or non-resident member) in `community_id`.
    pub fn is_traveler_in(&self, community_id: &str) -> bool {
        self.residency_in(community_id) == Some(ResidencyStatus::Traveler)
    }

    /// Optional display for active community, e.g. `"Traveler · village_x"`.
    pub fn active_residency_display(&self) -> Option<String> {
        let id = self.active_community_id.as_deref()?;
        self.membership(id).map(|m| m.display_line())
    }

    /// Join or refresh presence as **traveler** (does not count toward density by default).
    pub fn enter_as_traveler(&mut self, community_id: impl Into<String>, tick: Option<u64>) {
        let id = community_id.into();
        let mut m = self
            .community_memberships
            .remove(&id)
            .unwrap_or_else(|| CommunityMembership::traveler(&id, tick));
        m.community_id = id.clone();
        if m.joined_tick.is_none() {
            m.joined_tick = tick;
        }
        // Demote resident → traveler if re-entering as traveler explicitly
        if m.status == ResidencyStatus::Resident {
            m.status = ResidencyStatus::Traveler;
            m.resident_since_tick = None;
        } else {
            m.status = ResidencyStatus::Traveler;
        }
        self.community_memberships.insert(id.clone(), m);
        self.active_community_id = Some(id);
    }

    /// Promote to **resident** of `community_id` (counts toward local context).
    ///
    /// Creates membership if missing. Sets active community.
    pub fn become_resident(&mut self, community_id: impl Into<String>, tick: Option<u64>) {
        let id = community_id.into();
        let mut m = self
            .community_memberships
            .remove(&id)
            .unwrap_or_else(|| CommunityMembership::resident(&id, tick));
        m.community_id = id.clone();
        m.status = ResidencyStatus::Resident;
        if m.joined_tick.is_none() {
            m.joined_tick = tick;
        }
        if m.resident_since_tick.is_none() {
            m.resident_since_tick = tick;
        }
        self.community_memberships.insert(id.clone(), m);
        self.active_community_id = Some(id);
    }

    /// Leave a community (drops membership). Clears active if it matched.
    pub fn leave_community(&mut self, community_id: &str) {
        self.community_memberships.remove(community_id);
        if self.active_community_id.as_deref() == Some(community_id) {
            self.active_community_id = None;
        }
    }
}


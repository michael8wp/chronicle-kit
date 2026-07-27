//! World **context** vs personal **profile** resolve.
//!
//! Context is the **majority floor** of societal tech (default: flags held by
//! ≥80% of a population sample) — not the bleeding edge. Individuals may be
//! ahead (frontier) and should be rewardable. See design Appendix B.

use crate::error::JoinError;
use era_skills::{ContentPack, Profile, Rank};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Default population fraction that must hold a tech for it to enter context.
///
/// “About 80% of agents are at least this far” — not the top innovators.
pub const DEFAULT_CONTEXT_MIN_FRACTION: f64 = 0.80;

/// Default effectiveness multiplier when a use is allowed only via personal
/// frontier tech (context lacks the flag). Hosts may ignore or re-scale.
pub const DEFAULT_FRONTIER_EFFECTIVENESS_BONUS: f64 = 1.15;

/// Effectiveness scale for ranks when a use is allowed.
pub fn rank_effectiveness(rank: Rank) -> f64 {
    match rank {
        Rank::Basic => 0.50,
        Rank::Intermediate => 0.75,
        Rank::Advanced => 1.00,
    }
}

/// How [`UseRequirement::required_tech`] is checked against context / person.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TechAccess {
    /// Tech must be on the **context** (common world / majority floor). Default.
    ///
    /// Use for buying common goods, ambient society procedures, “the town has X.”
    #[default]
    RequireContext,
    /// Context has the tech **or** the profile unlocks it via `unlocks_tech` skills.
    ///
    /// Use for personal craft / frontier practice when innovators act before
    /// the majority catches up. Sets [`UseOutcome::Allowed::frontier`] when
    /// personal path was needed.
    ContextOrPersonalUnlock,
}

/// Config for deriving context tech flags from a population of profiles.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContextDeriveConfig {
    /// Minimum fraction of profiles that must unlock a tech (clamped to (0, 1]).
    /// Default [`DEFAULT_CONTEXT_MIN_FRACTION`] (0.80).
    pub min_fraction: f64,
}

impl Default for ContextDeriveConfig {
    fn default() -> Self {
        Self {
            min_fraction: DEFAULT_CONTEXT_MIN_FRACTION,
        }
    }
}

/// World / campaign setting: **majority** tech and item availability.
///
/// Not the absolute bleeding edge of the most advanced players. Prefer
/// [`derive_tech_flags`] from population snapshots, or hand-authored samples
/// for offline packs. Hosts advance silently or with narrative.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ContextState {
    /// Stable context id (e.g. `ctx_neo_village`, `ctx_bronze_town`).
    pub id: String,
    /// Optional framing era label (may differ from profile.era_id).
    #[serde(default)]
    pub era_id: Option<String>,
    /// Majority-floor tech flags (`tech_bronze`, …).
    #[serde(default)]
    pub tech_flags: BTreeSet<String>,
    /// Item classes available for common access checks.
    #[serde(default)]
    pub item_classes: BTreeSet<String>,
}

impl ContextState {
    /// Build an empty context shell with the given id.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            ..Default::default()
        }
    }

    /// Whether a tech flag is present (majority floor).
    pub fn has_tech(&self, flag: &str) -> bool {
        self.tech_flags.contains(flag)
    }

    /// Whether an item class is available.
    pub fn has_item_class(&self, class: &str) -> bool {
        self.item_classes.contains(class)
    }

    /// Replace tech flags (e.g. after [`derive_tech_flags`]).
    pub fn set_tech_flags(&mut self, flags: BTreeSet<String>) {
        self.tech_flags = flags;
    }
}

/// Derive majority-floor tech flags from a population.
///
/// For each tech declared in content (`simulation.unlocks_tech`):
/// include it iff `holders / population >= min_fraction`.
///
/// Empty population → empty set. Techs only a small elite hold stay **out**
/// of context (frontier reward stays with those individuals).
pub fn derive_tech_flags(
    pack: &ContentPack,
    profiles: &[&Profile],
    config: &ContextDeriveConfig,
) -> BTreeSet<String> {
    let n = profiles.len();
    if n == 0 {
        return BTreeSet::new();
    }
    let min_f = if config.min_fraction.is_finite() {
        config.min_fraction.clamp(0.0, 1.0)
    } else {
        DEFAULT_CONTEXT_MIN_FRACTION
    };
    // Need at least this many holders (ceil for fairness on small N)
    let need = ((n as f64) * min_f).ceil() as usize;
    let need = need.max(if min_f > 0.0 { 1 } else { 0 });

    let mut out = BTreeSet::new();
    for tech in pack.all_unlockable_techs() {
        let holders = profiles
            .iter()
            .filter(|p| pack.profile_unlocks_tech(p, &tech))
            .count();
        if holders >= need {
            out.insert(tech);
        }
    }
    out
}

/// Build a [`ContextState`] shell with derived tech flags (item classes left empty).
pub fn context_from_population(
    id: impl Into<String>,
    era_id: Option<String>,
    pack: &ContentPack,
    profiles: &[&Profile],
    config: &ContextDeriveConfig,
) -> ContextState {
    let mut ctx = ContextState::new(id);
    ctx.era_id = era_id;
    ctx.tech_flags = derive_tech_flags(pack, profiles, config);
    ctx
}

/// Loaded world contexts by id (`data/contexts/*.json`).
#[derive(Debug, Clone, Default)]
pub struct ContextPack {
    contexts: BTreeMap<String, ContextState>,
}

impl ContextPack {
    /// Load all `*.json` context objects from a directory.
    pub fn load_dir(path: impl AsRef<Path>) -> Result<Self, JoinError> {
        let dir = path.as_ref();
        let mut contexts = BTreeMap::new();
        if !dir.is_dir() {
            return Ok(Self::default());
        }
        for entry in fs::read_dir(dir).map_err(|source| JoinError::Io {
            path: dir.to_path_buf(),
            source,
        })? {
            let entry = entry.map_err(|source| JoinError::Io {
                path: dir.to_path_buf(),
                source,
            })?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let raw = fs::read_to_string(&path).map_err(|source| JoinError::Io {
                path: path.clone(),
                source,
            })?;
            if raw.contains("//") {
                return Err(JoinError::Parse {
                    path: path.clone(),
                    message: "JSON comments (//) are forbidden".into(),
                });
            }
            let state: ContextState = serde_json::from_str(&raw).map_err(|e| JoinError::Parse {
                path: path.clone(),
                message: e.to_string(),
            })?;
            if contexts.insert(state.id.clone(), state).is_some() {
                return Err(JoinError::DuplicateId {
                    id: "context".into(),
                });
            }
        }
        Ok(Self { contexts })
    }

    /// Lookup by id.
    pub fn get(&self, id: &str) -> Option<&ContextState> {
        self.contexts.get(id)
    }

    /// Require context by id.
    pub fn require(&self, id: &str) -> Result<&ContextState, JoinError> {
        self.get(id).ok_or_else(|| JoinError::UnknownContext {
            id: id.to_string(),
        })
    }

    /// Number of loaded contexts.
    pub fn len(&self) -> usize {
        self.contexts.len()
    }

    /// True if no contexts loaded.
    pub fn is_empty(&self) -> bool {
        self.contexts.is_empty()
    }
}

/// Minimum skill requirement for a use.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SkillReq {
    /// Skill id that must appear on the profile.
    pub skill_id: String,
    /// Minimum rank (inclusive).
    pub min_rank: Rank,
}

impl SkillReq {
    /// Require `skill_id` at least `min_rank`.
    pub fn new(skill_id: impl Into<String>, min_rank: Rank) -> Self {
        Self {
            skill_id: skill_id.into(),
            min_rank,
        }
    }
}

/// Gates for attempting an action or using an item class.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UseRequirement {
    /// Optional host-facing id for logs (`wield_steel_sword`).
    #[serde(default)]
    pub id: String,
    /// Tech flags involved in this use (see [`TechAccess`]).
    #[serde(default)]
    pub required_tech: Vec<String>,
    /// How tech flags are checked. Default: context only (majority world).
    #[serde(default)]
    pub tech_access: TechAccess,
    /// All of these item classes must be on the context (common availability).
    #[serde(default)]
    pub required_item_classes: Vec<String>,
    /// All of these skills must be on the profile at min rank.
    #[serde(default)]
    pub required_skills: Vec<SkillReq>,
    /// Multiplier applied when `frontier` is true (default 1.15).
    #[serde(default = "default_frontier_bonus")]
    pub frontier_effectiveness_bonus: f64,
}

fn default_frontier_bonus() -> f64 {
    DEFAULT_FRONTIER_EFFECTIVENESS_BONUS
}

/// Why a use was denied.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DenyReason {
    /// Context lacks a required tech flag (and personal unlock not allowed / missing).
    MissingTech {
        /// Flag that was required.
        flag: String,
    },
    /// Context lacks a required item class.
    MissingItemClass {
        /// Class that was required.
        class: String,
    },
    /// Profile lacks a required skill entirely.
    MissingSkill {
        /// Skill id.
        skill_id: String,
    },
    /// Profile has the skill but rank is below minimum.
    RankTooLow {
        /// Skill id.
        skill_id: String,
        /// Rank on profile.
        have: Rank,
        /// Rank required.
        need: Rank,
    },
}

/// Result of [`can_use`] / [`can_use_with_pack`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UseOutcome {
    /// Gates passed.
    Allowed {
        /// Scale for host math (damage, quality, speed, …).
        effectiveness: f64,
        /// True if any required tech was satisfied only via personal unlock
        /// (context lacked it). Hosts should reward frontier play here.
        frontier: bool,
    },
    /// One or more gates failed.
    Denied {
        /// First failing reason (check order: tech, item, skill, rank).
        reason: DenyReason,
    },
}

impl UseOutcome {
    /// True if [`UseOutcome::Allowed`].
    pub fn is_allowed(&self) -> bool {
        matches!(self, UseOutcome::Allowed { .. })
    }

    /// Effectiveness if allowed.
    pub fn effectiveness(&self) -> Option<f64> {
        match self {
            UseOutcome::Allowed { effectiveness, .. } => Some(*effectiveness),
            UseOutcome::Denied { .. } => None,
        }
    }

    /// Whether this was a frontier (ahead of majority context) success.
    pub fn is_frontier(&self) -> bool {
        matches!(
            self,
            UseOutcome::Allowed {
                frontier: true,
                ..
            }
        )
    }
}

/// Resolve use with **context-only** tech checks (no personal unlock path).
///
/// For `TechAccess::ContextOrPersonalUnlock`, prefer [`can_use_with_pack`].
/// Without a pack, personal unlock cannot be verified → tech must be on context.
pub fn can_use(profile: &Profile, context: &ContextState, req: &UseRequirement) -> UseOutcome {
    can_use_with_pack(profile, context, req, None)
}

/// Resolve use; pass `Some(pack)` so personal `unlocks_tech` can satisfy
/// [`TechAccess::ContextOrPersonalUnlock`].
pub fn can_use_with_pack(
    profile: &Profile,
    context: &ContextState,
    req: &UseRequirement,
    pack: Option<&ContentPack>,
) -> UseOutcome {
    let mut frontier = false;

    for flag in &req.required_tech {
        let in_context = context.has_tech(flag);
        match req.tech_access {
            TechAccess::RequireContext => {
                if !in_context {
                    return UseOutcome::Denied {
                        reason: DenyReason::MissingTech { flag: flag.clone() },
                    };
                }
            }
            TechAccess::ContextOrPersonalUnlock => {
                if in_context {
                    continue;
                }
                let personal = pack
                    .map(|p| p.profile_unlocks_tech(profile, flag))
                    .unwrap_or(false);
                if personal {
                    frontier = true;
                } else {
                    return UseOutcome::Denied {
                        reason: DenyReason::MissingTech { flag: flag.clone() },
                    };
                }
            }
        }
    }

    for class in &req.required_item_classes {
        if !context.has_item_class(class) {
            return UseOutcome::Denied {
                reason: DenyReason::MissingItemClass {
                    class: class.clone(),
                },
            };
        }
    }

    if req.required_skills.is_empty() {
        let mut eff = 1.0;
        if frontier {
            eff *= frontier_bonus(req);
        }
        return UseOutcome::Allowed {
            effectiveness: eff.min(1.5), // soft cap so bonus cannot explode
            frontier,
        };
    }

    let mut min_eff = 1.0_f64;
    for sk in &req.required_skills {
        let Some(have) = profile.skill_ranks.get(&sk.skill_id).copied() else {
            return UseOutcome::Denied {
                reason: DenyReason::MissingSkill {
                    skill_id: sk.skill_id.clone(),
                },
            };
        };
        if have < sk.min_rank {
            return UseOutcome::Denied {
                reason: DenyReason::RankTooLow {
                    skill_id: sk.skill_id.clone(),
                    have,
                    need: sk.min_rank,
                },
            };
        }
        min_eff = min_eff.min(rank_effectiveness(have));
    }

    if frontier {
        min_eff *= frontier_bonus(req);
    }

    UseOutcome::Allowed {
        effectiveness: min_eff.min(1.5),
        frontier,
    }
}

fn frontier_bonus(req: &UseRequirement) -> f64 {
    let b = req.frontier_effectiveness_bonus;
    if b.is_finite() && b > 0.0 {
        b
    } else {
        DEFAULT_FRONTIER_EFFECTIVENESS_BONUS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::{mint, workspace_data_dir, MintConstraints, ProfileProvenance};
    use std::collections::BTreeMap;

    fn profile_with(skills: &[(&str, Rank)]) -> Profile {
        let mut skill_ids = Vec::new();
        let mut skill_ranks = BTreeMap::new();
        for (id, rank) in skills {
            skill_ids.push((*id).to_string());
            skill_ranks.insert((*id).to_string(), *rank);
        }
        skill_ids.sort();
        Profile {
            era_id: "NEO".into(),
            occupation_id: "job_test".into(),
            occupation_stage: era_skills::OccupationStage::Qualified,
            skill_ids,
            skill_ranks,
            skill_last_used: BTreeMap::new(),
            skill_practice: BTreeMap::new(),
            tags: vec![],
            community_memberships: BTreeMap::new(),
            active_community_id: None,
            seed: 0,
            content_version: "0.2.0".into(),
            provenance: ProfileProvenance {
                kind: "test".into(),
                minted_at: None,
                content_version: "0.2.0".into(),
            },
        }
    }

    fn industrial_context() -> ContextState {
        let mut ctx = ContextState::new("ctx_pre_internet_industrial");
        ctx.era_id = Some("IND".into());
        ctx.tech_flags.insert("tech_steel_weapons".into());
        ctx.item_classes.insert("steel_sword".into());
        ctx
    }

    fn wield_steel_sword() -> UseRequirement {
        UseRequirement {
            id: "wield_steel_sword".into(),
            required_tech: vec!["tech_steel_weapons".into()],
            tech_access: TechAccess::RequireContext,
            required_item_classes: vec!["steel_sword".into()],
            required_skills: vec![SkillReq::new("skill_swordsmanship", Rank::Basic)],
            frontier_effectiveness_bonus: DEFAULT_FRONTIER_EFFECTIVENESS_BONUS,
        }
    }

    #[test]
    fn neo_profile_in_industrial_context_needs_skill_not_iron_biography() {
        let ctx = industrial_context();
        let req = wield_steel_sword();
        let unskilled = profile_with(&[]);
        assert!(matches!(
            can_use(&unskilled, &ctx, &req),
            UseOutcome::Denied {
                reason: DenyReason::MissingSkill { .. }
            }
        ));
        let skilled = profile_with(&[("skill_swordsmanship", Rank::Intermediate)]);
        assert_eq!(
            can_use(&skilled, &ctx, &req),
            UseOutcome::Allowed {
                effectiveness: 0.75,
                frontier: false
            }
        );
    }

    #[test]
    fn steel_sword_denied_without_world_tech() {
        let neo_world = ContextState::new("ctx_neo_village");
        let skilled = profile_with(&[("skill_swordsmanship", Rank::Advanced)]);
        let out = can_use(&skilled, &neo_world, &wield_steel_sword());
        assert!(matches!(
            out,
            UseOutcome::Denied {
                reason: DenyReason::MissingTech { .. }
            }
        ));
    }

    #[test]
    fn rank_too_low_denied() {
        let ctx = industrial_context();
        let mut req = wield_steel_sword();
        req.required_skills = vec![SkillReq::new("skill_swordsmanship", Rank::Advanced)];
        let basic = profile_with(&[("skill_swordsmanship", Rank::Basic)]);
        assert!(matches!(
            can_use(&basic, &ctx, &req),
            UseOutcome::Denied {
                reason: DenyReason::RankTooLow { .. }
            }
        ));
    }

    #[test]
    fn access_only_no_skills_full_effectiveness() {
        let ctx = industrial_context();
        let req = UseRequirement {
            id: "see_steel_sword".into(),
            required_tech: vec!["tech_steel_weapons".into()],
            ..Default::default()
        };
        let neo = profile_with(&[]);
        assert_eq!(
            can_use(&neo, &ctx, &req),
            UseOutcome::Allowed {
                effectiveness: 1.0,
                frontier: false
            }
        );
    }

    #[test]
    fn frontier_personal_unlock_when_context_behind() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        // Majority context has no bronze
        let ctx = ContextState::new("ctx_early_village");
        let smith = mint(
            &pack,
            "BRZ",
            1,
            &MintConstraints {
                occupation_id: Some("job_bronze_smith".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(pack.profile_unlocks_tech(&smith, "tech_bronze"));

        let req = UseRequirement {
            id: "cast_bronze_blade".into(),
            required_tech: vec!["tech_bronze".into()],
            tech_access: TechAccess::ContextOrPersonalUnlock,
            required_item_classes: vec![],
            required_skills: vec![SkillReq::new(
                "skill_bronze_weapon_smithing",
                Rank::Basic,
            )],
            frontier_effectiveness_bonus: 1.15,
        };

        // Without pack: cannot verify personal unlock
        assert!(matches!(
            can_use(&smith, &ctx, &req),
            UseOutcome::Denied {
                reason: DenyReason::MissingTech { .. }
            }
        ));

        let out = can_use_with_pack(&smith, &ctx, &req, Some(&pack));
        assert!(out.is_frontier());
        let eff = out.effectiveness().unwrap();
        // basic 0.5 * 1.15
        assert!((eff - 0.575).abs() < 1e-9);
    }

    #[test]
    fn derive_tech_requires_majority_not_elite() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let common = mint(
            &pack,
            "NEO",
            1,
            &MintConstraints {
                occupation_id: Some("job_plant_selector".into()),
                max_skills: Some(2),
                ..Default::default()
            },
        )
        .unwrap();
        let elite = mint(
            &pack,
            "BRZ",
            2,
            &MintConstraints {
                occupation_id: Some("job_bronze_smith".into()),
                ..Default::default()
            },
        )
        .unwrap();

        // 10 common + 1 elite → bronze holders = 1/11 < 80%
        let mut pop: Vec<Profile> = (0..10)
            .map(|i| {
                mint(
                    &pack,
                    "NEO",
                    10 + i,
                    &MintConstraints {
                        occupation_id: Some("job_plant_selector".into()),
                        max_skills: Some(2),
                        ..Default::default()
                    },
                )
                .unwrap()
            })
            .collect();
        pop.push(elite.clone());
        let refs: Vec<&Profile> = pop.iter().collect();
        let flags = derive_tech_flags(&pack, &refs, &ContextDeriveConfig::default());
        assert!(
            !flags.contains("tech_bronze"),
            "elite minority must not set context bronze"
        );
        // agriculture-ish should be common among plant selectors
        assert!(
            flags.contains("tech_early_agriculture"),
            "majority plant skills should set early agriculture; got {flags:?}"
        );

        // If almost everyone is a bronze smith, bronze enters context
        let smiths: Vec<Profile> = (0..10)
            .map(|i| {
                mint(
                    &pack,
                    "BRZ",
                    100 + i,
                    &MintConstraints {
                        occupation_id: Some("job_bronze_smith".into()),
                        ..Default::default()
                    },
                )
                .unwrap()
            })
            .collect();
        let srefs: Vec<&Profile> = smiths.iter().collect();
        let flags2 = derive_tech_flags(&pack, &srefs, &ContextDeriveConfig::default());
        assert!(flags2.contains("tech_bronze"));
        let _ = common;
    }

    #[test]
    fn load_workspace_contexts() {
        let dir = workspace_data_dir().join("contexts");
        let pack = ContextPack::load_dir(&dir).expect("load contexts");
        assert!(pack.len() >= 3);
        let brz = pack.require("ctx_bronze_town").unwrap();
        assert!(brz.has_tech("tech_bronze"));
    }

    #[test]
    fn majority_forgets_foundations_context_drops_ag_tech() {
        use era_skills::{atrophy_unused_skills, record_skill_use, AtrophyConfig};

        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let cfg_atr = AtrophyConfig { idle_ticks: 50 };

        let mut pop: Vec<Profile> = (0..10)
            .map(|i| {
                mint(
                    &pack,
                    "NEO",
                    200 + i,
                    &MintConstraints {
                        occupation_id: Some("job_plant_selector".into()),
                        max_skills: Some(2),
                        ..Default::default()
                    },
                )
                .unwrap()
            })
            .collect();

        let mut smith = mint(
            &pack,
            "BRZ",
            999,
            &MintConstraints {
                occupation_id: Some("job_bronze_smith".into()),
                ..Default::default()
            },
        )
        .unwrap();

        let refs: Vec<&Profile> = pop.iter().chain(std::iter::once(&smith)).collect();
        let flags_before = derive_tech_flags(&pack, &refs, &ContextDeriveConfig::default());
        assert!(flags_before.contains("tech_early_agriculture"));

        for p in &mut pop {
            for t in [50u64, 100, 150, 200, 250, 300] {
                atrophy_unused_skills(p, t, &cfg_atr);
            }
        }
        for t in [50u64, 100, 150, 200, 250, 300] {
            record_skill_use(&mut smith, "skill_bronze_weapon_smithing", t);
            atrophy_unused_skills(&mut smith, t, &cfg_atr);
        }

        assert!(pack.profile_unlocks_tech(&smith, "tech_bronze"));

        let refs2: Vec<&Profile> = pop.iter().chain(std::iter::once(&smith)).collect();
        let flags_after = derive_tech_flags(&pack, &refs2, &ContextDeriveConfig::default());
        assert!(
            !flags_after.contains("tech_early_agriculture"),
            "majority forgot foundations → ag leaves context; {flags_after:?}"
        );
        assert!(
            !flags_after.contains("tech_bronze"),
            "single practicing smith is frontier, not majority"
        );
    }

    #[test]
    fn bronze_spear_needs_context_and_smith_skill_example() {
        let ctx = ContextPack::load_dir(workspace_data_dir().join("contexts"))
            .unwrap()
            .require("ctx_bronze_town")
            .unwrap()
            .clone();
        let req = UseRequirement {
            id: "wield_bronze_spear".into(),
            required_tech: vec!["tech_bronze".into()],
            required_item_classes: vec!["bronze_spear".into()],
            required_skills: vec![SkillReq::new("skill_bronze_weapon_smithing", Rank::Basic)],
            ..Default::default()
        };
        let unskilled = profile_with(&[]);
        assert!(matches!(
            can_use(&unskilled, &ctx, &req),
            UseOutcome::Denied {
                reason: DenyReason::MissingSkill { .. }
            }
        ));
        let smith = profile_with(&[("skill_bronze_weapon_smithing", Rank::Basic)]);
        assert_eq!(
            can_use(&smith, &ctx, &req),
            UseOutcome::Allowed {
                effectiveness: 0.5,
                frontier: false
            }
        );
    }
}

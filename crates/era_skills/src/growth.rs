//! Skill growth: practiced skills promote up the rank ladder.
//!
//! Mirrors [`crate::atrophy`]: hosts call [`practice_skill`] (or
//! [`record_skill_use`] + [`apply_skill_growth`]) when an agent works a skill.
//! Promotion is deterministic and host-time free — only use counts matter.
//!
//! Ladder: Basic → Intermediate → Advanced (cap). Practice counters reset on
//! promote, demote, or drop so growth and atrophy stay symmetric.

use crate::atrophy::record_skill_use;
use crate::types::{Profile, Rank};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Default uses required for each promotion step.
pub const DEFAULT_USES_PER_PROMOTION: u32 = 5;

/// Config for practice-based rank growth.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GrowthConfig {
    /// Uses toward next rank before Basic→Intermediate or Intermediate→Advanced.
    /// Clamped to at least 1 at apply time.
    pub uses_per_promotion: u32,
}

impl Default for GrowthConfig {
    fn default() -> Self {
        Self {
            uses_per_promotion: DEFAULT_USES_PER_PROMOTION,
        }
    }
}

/// What happened to one skill during a growth apply.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum GrowthEvent {
    /// Rank raised by one step.
    Promoted {
        /// Skill id.
        skill_id: String,
        /// Rank before promotion.
        from: Rank,
        /// Rank after promotion.
        to: Rank,
    },
}

/// Record practice and apply growth in one call.
///
/// Updates `skill_last_used` (anti-atrophy), increments `skill_practice`, and
/// promotes when the counter reaches `config.uses_per_promotion`.
///
/// No-op (returns `None`) if the skill is not on the profile.
pub fn practice_skill(
    profile: &mut Profile,
    skill_id: &str,
    at_tick: u64,
    config: &GrowthConfig,
) -> Option<GrowthEvent> {
    if !profile.skill_ids.iter().any(|s| s == skill_id) {
        return None;
    }
    record_skill_use(profile, skill_id, at_tick);
    apply_skill_growth(profile, skill_id, config)
}

/// Increment practice for a skill already marked used; promote if threshold met.
///
/// Prefer [`practice_skill`] unless the host already called
/// [`record_skill_use`] in the same action.
///
/// - Missing practice entry → starts at 0, then +1.
/// - Advanced skills accumulate no further useful practice (counter stays 0).
/// - On promote, practice resets to 0.
///
/// Returns `Some(Promoted)` when a rank step occurred; otherwise `None`.
pub fn apply_skill_growth(
    profile: &mut Profile,
    skill_id: &str,
    config: &GrowthConfig,
) -> Option<GrowthEvent> {
    if !profile.skill_ids.iter().any(|s| s == skill_id) {
        return None;
    }
    let need = config.uses_per_promotion.max(1);
    let rank = profile.skill_ranks.get(skill_id).copied()?;

    // Cap: Advanced cannot promote further.
    if rank == Rank::Advanced {
        profile.skill_practice.insert(skill_id.to_string(), 0);
        return None;
    }

    let count = profile
        .skill_practice
        .get(skill_id)
        .copied()
        .unwrap_or(0)
        .saturating_add(1);

    if count < need {
        profile
            .skill_practice
            .insert(skill_id.to_string(), count);
        return None;
    }

    let (from, to) = match rank {
        Rank::Basic => (Rank::Basic, Rank::Intermediate),
        Rank::Intermediate => (Rank::Intermediate, Rank::Advanced),
        Rank::Advanced => unreachable!("checked above"),
    };
    profile.skill_ranks.insert(skill_id.to_string(), to);
    profile.skill_practice.insert(skill_id.to_string(), 0);
    Some(GrowthEvent::Promoted {
        skill_id: skill_id.to_string(),
        from,
        to,
    })
}

/// Convenience: practice one skill on every profile that has it (same tick / config).
pub fn practice_population(
    profiles: &mut [Profile],
    skill_id: &str,
    at_tick: u64,
    config: &GrowthConfig,
) -> BTreeMap<usize, GrowthEvent> {
    let mut all = BTreeMap::new();
    for (i, p) in profiles.iter_mut().enumerate() {
        if let Some(ev) = practice_skill(p, skill_id, at_tick, config) {
            all.insert(i, ev);
        }
    }
    all
}

/// Clear practice progress for a skill (used by atrophy demote/drop).
pub(crate) fn clear_practice(profile: &mut Profile, skill_id: &str) {
    profile.skill_practice.remove(skill_id);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{workspace_data_dir, ContentPack};
    use crate::mint::mint;
    use crate::types::MintConstraints;

    fn pack() -> ContentPack {
        ContentPack::load_dir(workspace_data_dir()).unwrap()
    }

    fn plant_profile() -> Profile {
        mint(
            &pack(),
            "NEO",
            11,
            &MintConstraints {
                occupation_id: Some("job_plant_selector".into()),
                max_skills: Some(2),
                ..Default::default()
            },
        )
        .unwrap()
    }

    #[test]
    fn practice_promotes_basic_to_intermediate() {
        let mut p = plant_profile();
        let sid = p.skill_ids[0].clone();
        p.skill_ranks.insert(sid.clone(), Rank::Basic);
        p.skill_practice.clear();
        let cfg = GrowthConfig {
            uses_per_promotion: 3,
        };
        assert!(practice_skill(&mut p, &sid, 1, &cfg).is_none());
        assert!(practice_skill(&mut p, &sid, 2, &cfg).is_none());
        let ev = practice_skill(&mut p, &sid, 3, &cfg).expect("promote");
        assert_eq!(
            ev,
            GrowthEvent::Promoted {
                skill_id: sid.clone(),
                from: Rank::Basic,
                to: Rank::Intermediate,
            }
        );
        assert_eq!(p.skill_ranks.get(&sid), Some(&Rank::Intermediate));
        assert_eq!(p.skill_practice.get(&sid), Some(&0));
        assert_eq!(p.skill_last_used.get(&sid), Some(&3));
    }

    #[test]
    fn practice_promotes_intermediate_to_advanced_then_caps() {
        let mut p = plant_profile();
        let sid = p.skill_ids[0].clone();
        p.skill_ranks.insert(sid.clone(), Rank::Intermediate);
        p.skill_practice.clear();
        let cfg = GrowthConfig {
            uses_per_promotion: 2,
        };
        assert!(practice_skill(&mut p, &sid, 1, &cfg).is_none());
        let ev = practice_skill(&mut p, &sid, 2, &cfg).unwrap();
        assert!(matches!(
            ev,
            GrowthEvent::Promoted {
                from: Rank::Intermediate,
                to: Rank::Advanced,
                ..
            }
        ));
        // Further practice does not promote past Advanced.
        for t in 3..10 {
            assert!(practice_skill(&mut p, &sid, t, &cfg).is_none());
        }
        assert_eq!(p.skill_ranks.get(&sid), Some(&Rank::Advanced));
    }

    #[test]
    fn unknown_skill_is_noop() {
        let mut p = plant_profile();
        let cfg = GrowthConfig::default();
        assert!(practice_skill(&mut p, "skill_does_not_exist", 1, &cfg).is_none());
    }

    #[test]
    fn needs_full_threshold_again_after_promote() {
        let mut p = plant_profile();
        let sid = p.skill_ids[0].clone();
        p.skill_ranks.insert(sid.clone(), Rank::Basic);
        let cfg = GrowthConfig {
            uses_per_promotion: 2,
        };
        practice_skill(&mut p, &sid, 1, &cfg);
        practice_skill(&mut p, &sid, 2, &cfg); // → Intermediate, practice 0
        assert_eq!(p.skill_ranks.get(&sid), Some(&Rank::Intermediate));
        // One use not enough for Intermediate → Advanced
        assert!(practice_skill(&mut p, &sid, 3, &cfg).is_none());
        assert_eq!(p.skill_practice.get(&sid), Some(&1));
        assert!(practice_skill(&mut p, &sid, 4, &cfg).is_some());
        assert_eq!(p.skill_ranks.get(&sid), Some(&Rank::Advanced));
    }
}

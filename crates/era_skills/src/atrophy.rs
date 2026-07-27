//! Skill atrophy: unused skills demote and can drop off a living [`Profile`].
//!
//! Hosts call [`record_skill_use`] when an agent practices a skill, then
//! periodically [`atrophy_unused_skills`]. Re-run context
//! [`chronicle_join::derive_tech_flags`] afterward so majority-floor tech can
//! **fall out** of the world when enough people forget foundational skills —
//! while still-used modern skills keep their tech alive.

use crate::types::{Profile, Rank};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Default idle ticks before one demotion step (host time unit).
pub const DEFAULT_ATROPHY_IDLE_TICKS: u64 = 1_000;

/// Config for unused-skill decay.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AtrophyConfig {
    /// Ticks without use before a skill demotes one rank (or drops if Basic).
    pub idle_ticks: u64,
}

impl Default for AtrophyConfig {
    fn default() -> Self {
        Self {
            idle_ticks: DEFAULT_ATROPHY_IDLE_TICKS,
        }
    }
}

/// What happened to one skill during an atrophy pass.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AtrophyEvent {
    /// Rank lowered by one step.
    Demoted {
        /// Skill id.
        skill_id: String,
        /// Rank before demotion.
        from: Rank,
        /// Rank after demotion.
        to: Rank,
    },
    /// Skill removed from the profile (was Basic and still idle).
    Dropped {
        /// Skill id.
        skill_id: String,
    },
}

/// Mark a skill as practiced at `at_tick` (host continuous clock).
///
/// No-op if the skill is not on the profile. Does not raise rank (training
/// systems are host-defined); only prevents atrophy for this skill.
pub fn record_skill_use(profile: &mut Profile, skill_id: &str, at_tick: u64) {
    if !profile.skill_ids.iter().any(|s| s == skill_id) {
        return;
    }
    profile.skill_last_used.insert(skill_id.to_string(), at_tick);
}

/// Demote or drop skills idle for at least `config.idle_ticks` since last use.
///
/// - Missing `skill_last_used` entry → last use treated as **0**.
/// - One step per skill per call: Advanced→Intermediate→Basic→**dropped**.
/// - After demotion (not drop), `skill_last_used` is set to `current_tick` so
///   the next demotion needs another full idle window (grace after decay).
/// - Skill ids re-sorted after drops.
///
/// Returns events in skill-id ASC order for determinism.
pub fn atrophy_unused_skills(
    profile: &mut Profile,
    current_tick: u64,
    config: &AtrophyConfig,
) -> Vec<AtrophyEvent> {
    let idle_need = config.idle_ticks.max(1);
    let mut events = Vec::new();

    let ids: Vec<String> = profile.skill_ids.clone();
    for skill_id in ids {
        let last = profile
            .skill_last_used
            .get(&skill_id)
            .copied()
            .unwrap_or(0);
        let idle = current_tick.saturating_sub(last);
        if idle < idle_need {
            continue;
        }

        let Some(rank) = profile.skill_ranks.get(&skill_id).copied() else {
            // Orphan id without rank — drop
            profile.skill_ids.retain(|s| s != &skill_id);
            profile.skill_last_used.remove(&skill_id);
            crate::growth::clear_practice(profile, &skill_id);
            events.push(AtrophyEvent::Dropped {
                skill_id: skill_id.clone(),
            });
            continue;
        };

        match rank {
            Rank::Advanced => {
                profile
                    .skill_ranks
                    .insert(skill_id.clone(), Rank::Intermediate);
                profile
                    .skill_last_used
                    .insert(skill_id.clone(), current_tick);
                crate::growth::clear_practice(profile, &skill_id);
                events.push(AtrophyEvent::Demoted {
                    skill_id,
                    from: Rank::Advanced,
                    to: Rank::Intermediate,
                });
            }
            Rank::Intermediate => {
                profile.skill_ranks.insert(skill_id.clone(), Rank::Basic);
                profile
                    .skill_last_used
                    .insert(skill_id.clone(), current_tick);
                crate::growth::clear_practice(profile, &skill_id);
                events.push(AtrophyEvent::Demoted {
                    skill_id,
                    from: Rank::Intermediate,
                    to: Rank::Basic,
                });
            }
            Rank::Basic => {
                profile.skill_ids.retain(|s| s != &skill_id);
                profile.skill_ranks.remove(&skill_id);
                profile.skill_last_used.remove(&skill_id);
                crate::growth::clear_practice(profile, &skill_id);
                events.push(AtrophyEvent::Dropped { skill_id });
            }
        }
    }

    profile.skill_ids.sort();
    events.sort_by(|a, b| skill_id_of(a).cmp(skill_id_of(b)));
    events
}

fn skill_id_of(e: &AtrophyEvent) -> &str {
    match e {
        AtrophyEvent::Demoted { skill_id, .. } | AtrophyEvent::Dropped { skill_id } => skill_id,
    }
}

/// Convenience: atrophy every profile in a slice (same clock / config).
pub fn atrophy_population(
    profiles: &mut [Profile],
    current_tick: u64,
    config: &AtrophyConfig,
) -> BTreeMap<usize, Vec<AtrophyEvent>> {
    let mut all = BTreeMap::new();
    for (i, p) in profiles.iter_mut().enumerate() {
        let ev = atrophy_unused_skills(p, current_tick, config);
        if !ev.is_empty() {
            all.insert(i, ev);
        }
    }
    all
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

    #[test]
    fn unused_basic_skill_drops() {
        let mut p = mint(
            &pack(),
            "NEO",
            1,
            &MintConstraints {
                occupation_id: Some("job_plant_selector".into()),
                max_skills: Some(2),
                ..Default::default()
            },
        )
        .unwrap();
        let before = p.skill_ids.len();
        assert!(before >= 1);
        let cfg = AtrophyConfig { idle_ticks: 10 };
        let ev = atrophy_unused_skills(&mut p, 10, &cfg);
        assert!(!ev.is_empty());
        for t in [20u64, 30, 40, 50, 60, 70, 80] {
            atrophy_unused_skills(&mut p, t, &cfg);
        }
        assert!(
            p.skill_ids.len() < before,
            "expected attrition, skills={:?}",
            p.skill_ids
        );
    }

    #[test]
    fn use_protects_skill_from_atrophy() {
        let mut p = mint(
            &pack(),
            "NEO",
            2,
            &MintConstraints {
                occupation_id: Some("job_plant_selector".into()),
                max_skills: Some(2),
                ..Default::default()
            },
        )
        .unwrap();
        let keep = p.skill_ids[0].clone();
        let cfg = AtrophyConfig { idle_ticks: 100 };
        record_skill_use(&mut p, &keep, 50);
        let ev = atrophy_unused_skills(&mut p, 100, &cfg);
        assert!(!ev.iter().any(
            |e| matches!(e, AtrophyEvent::Dropped { skill_id } if skill_id == &keep)
        ));
        assert!(p.skill_ids.iter().any(|s| s == &keep));
    }

    #[test]
    fn practiced_modern_skill_survives_while_foundations_drop() {
        let pack = pack();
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
        let cfg = AtrophyConfig { idle_ticks: 50 };
        let before = smith.skill_ids.len();
        for t in [50u64, 100, 150, 200, 250, 300] {
            record_skill_use(&mut smith, "skill_bronze_weapon_smithing", t);
            atrophy_unused_skills(&mut smith, t, &cfg);
        }
        assert!(
            smith
                .skill_ids
                .iter()
                .any(|s| s == "skill_bronze_weapon_smithing"),
            "practiced modern skill must remain"
        );
        assert!(
            pack.profile_unlocks_tech(&smith, "tech_bronze"),
            "modern skill still unlocks bronze tech"
        );
        // Foundations (clay/hearth/copper chain) should shrink if unused
        assert!(
            smith.skill_ids.len() < before
                || !smith
                    .skill_ids
                    .iter()
                    .any(|s| s == "skill_clay_and_earth_working"),
            "unused foundation skills should atrophy; skills={:?}",
            smith.skill_ids
        );
    }

    #[test]
    fn demote_advanced_before_drop() {
        let mut p = mint(
            &pack(),
            "NEO",
            3,
            &MintConstraints {
                occupation_id: Some("job_plant_selector".into()),
                max_skills: Some(2),
                ..Default::default()
            },
        )
        .unwrap();
        let sid = p.skill_ids[0].clone();
        p.skill_ranks.insert(sid.clone(), Rank::Advanced);
        p.skill_last_used.clear();
        let cfg = AtrophyConfig { idle_ticks: 5 };
        let ev = atrophy_unused_skills(&mut p, 5, &cfg);
        assert!(ev.iter().any(|e| matches!(
            e,
            AtrophyEvent::Demoted {
                from: Rank::Advanced,
                to: Rank::Intermediate,
                ..
            }
        )));
        assert_eq!(p.skill_ranks.get(&sid), Some(&Rank::Intermediate));
    }
}

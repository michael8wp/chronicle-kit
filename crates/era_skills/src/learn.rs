//! Learn new skills onto a living profile (blank arrivals and career pivots).
//!
//! Hosts mint unassigned agents (empty sheet), find mentors closest to a
//! **tech path** the world still needs, and call [`learn_skill`] so more people
//! unlock that tech — then re-run context `derive_tech_flags` so the majority
//! floor can rise when enough learners hold it.
//!
//! Dialogue / teaching UI is host-owned; this module is pure skill graph math.

use crate::content::ContentPack;
use crate::error::LearnError;
use crate::types::{Profile, Rank};
use std::collections::{BTreeMap, BTreeSet};

/// How strictly a mentor is required when learning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MentorPolicy {
    /// Solo learn allowed when prerequisites are already on the sheet.
    #[default]
    Optional,
    /// A mentor who knows the skill is required (apprenticeship).
    Required,
}

/// Options for [`learn_skill`].
#[derive(Debug, Clone, Copy)]
pub struct LearnConfig {
    /// Mentor gate policy.
    pub mentor: MentorPolicy,
}

impl Default for LearnConfig {
    fn default() -> Self {
        Self {
            mentor: MentorPolicy::Optional,
        }
    }
}

/// Skills that list `tech` in `simulation.unlocks_tech` (sorted).
pub fn skills_unlocking_tech(pack: &ContentPack, tech: &str) -> Vec<String> {
    let mut out: Vec<String> = pack
        .skill_ids()
        .filter(|sid| pack.techs_for_skill(sid).iter().any(|t| t == tech))
        .map(|s| s.to_string())
        .collect();
    out.sort();
    out
}

/// Full skill path for a tech: every skill that unlocks it, closed under prerequisites.
///
/// Sorted ASC. Empty if no skill declares the tech.
pub fn tech_skill_path(pack: &ContentPack, tech: &str) -> Result<Vec<String>, LearnError> {
    let roots = skills_unlocking_tech(pack, tech);
    if roots.is_empty() {
        return Ok(Vec::new());
    }
    let mut set = BTreeSet::new();
    for r in &roots {
        close_prereqs(pack, r, &mut set)?;
    }
    Ok(set.into_iter().collect())
}

fn close_prereqs(
    pack: &ContentPack,
    skill_id: &str,
    out: &mut BTreeSet<String>,
) -> Result<(), LearnError> {
    if out.contains(skill_id) {
        return Ok(());
    }
    let skill = pack.get_skill(skill_id).ok_or_else(|| LearnError::UnknownSkill {
        id: skill_id.to_string(),
    })?;
    for p in &skill.prerequisites {
        close_prereqs(pack, p, out)?;
    }
    out.insert(skill_id.to_string());
    Ok(())
}

/// Skills on `path` the profile does not yet have (path order preserved / sorted).
pub fn missing_on_path(profile: &Profile, path: &[String]) -> Vec<String> {
    let have: BTreeSet<&str> = profile.skill_ids.iter().map(|s| s.as_str()).collect();
    path.iter()
        .filter(|s| !have.contains(s.as_str()))
        .cloned()
        .collect()
}

/// Skills on `path` the learner can take **now** (all prereqs on sheet, not already known).
pub fn next_learnable_on_path(
    pack: &ContentPack,
    learner: &Profile,
    path: &[String],
) -> Result<Vec<String>, LearnError> {
    let have: BTreeSet<&str> = learner.skill_ids.iter().map(|s| s.as_str()).collect();
    let mut out = Vec::new();
    for sid in path {
        if have.contains(sid.as_str()) {
            continue;
        }
        let skill = pack.get_skill(sid).ok_or_else(|| LearnError::UnknownSkill {
            id: sid.clone(),
        })?;
        let ready = skill
            .prerequisites
            .iter()
            .all(|p| have.contains(p.as_str()));
        if ready {
            out.push(sid.clone());
        }
    }
    out.sort();
    Ok(out)
}

/// How many skills on `path` the mentor already holds (higher = closer to the path).
pub fn mentor_path_overlap(mentor: &Profile, path: &[String]) -> u32 {
    let have: BTreeSet<&str> = mentor.skill_ids.iter().map(|s| s.as_str()).collect();
    path.iter()
        .filter(|s| have.contains(s.as_str()))
        .count() as u32
}

/// Whether mentor knows `skill_id` at any rank.
pub fn mentor_knows(mentor: &Profile, skill_id: &str) -> bool {
    mentor.skill_ids.iter().any(|s| s == skill_id)
}

/// Rank mentors by proximity to `path` (overlap DESC, then index ASC for stability).
///
/// Returns `(index_in_input, overlap)` for mentors with overlap &gt; 0 first; zeros included last.
pub fn rank_mentors_for_path(mentors: &[&Profile], path: &[String]) -> Vec<(usize, u32)> {
    let mut scored: Vec<(usize, u32)> = mentors
        .iter()
        .enumerate()
        .map(|(i, m)| (i, mentor_path_overlap(m, path)))
        .collect();
    scored.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    scored
}

/// Best mentor index for a path, if any mentor has overlap &gt; 0.
pub fn best_mentor_for_path(mentors: &[&Profile], path: &[String]) -> Option<usize> {
    rank_mentors_for_path(mentors, path)
        .into_iter()
        .find(|(_, score)| *score > 0)
        .map(|(i, _)| i)
}

/// Check whether `learner` may learn `skill_id` under `config` (no mutation).
pub fn can_learn_skill(
    pack: &ContentPack,
    learner: &Profile,
    skill_id: &str,
    mentor: Option<&Profile>,
    config: &LearnConfig,
) -> Result<(), LearnError> {
    let skill = pack.get_skill(skill_id).ok_or_else(|| LearnError::UnknownSkill {
        id: skill_id.to_string(),
    })?;
    if learner.skill_ids.iter().any(|s| s == skill_id) {
        return Err(LearnError::AlreadyKnown {
            id: skill_id.to_string(),
        });
    }
    let have: BTreeSet<&str> = learner.skill_ids.iter().map(|s| s.as_str()).collect();
    let missing: Vec<String> = skill
        .prerequisites
        .iter()
        .filter(|p| !have.contains(p.as_str()))
        .cloned()
        .collect();
    if !missing.is_empty() {
        return Err(LearnError::MissingPrerequisites {
            id: skill_id.to_string(),
            missing,
        });
    }
    match config.mentor {
        MentorPolicy::Required => match mentor {
            None => {
                return Err(LearnError::MentorRequired {
                    id: skill_id.to_string(),
                })
            }
            Some(m) if !mentor_knows(m, skill_id) => {
                return Err(LearnError::MentorLacksSkill {
                    id: skill_id.to_string(),
                })
            }
            Some(_) => {}
        },
        MentorPolicy::Optional => {
            if let Some(m) = mentor {
                if !mentor_knows(m, skill_id) {
                    return Err(LearnError::MentorLacksSkill {
                        id: skill_id.to_string(),
                    });
                }
            }
        }
    }
    Ok(())
}

/// Add `skill_id` to the learner at [`Rank::Basic`] if [`can_learn_skill`] passes.
///
/// Does **not** change occupation. Host may later assign a job when gates exist.
/// After many learners unlock a tech, re-derive context majority flags.
pub fn learn_skill(
    pack: &ContentPack,
    learner: &mut Profile,
    skill_id: &str,
    mentor: Option<&Profile>,
    config: &LearnConfig,
) -> Result<(), LearnError> {
    can_learn_skill(pack, learner, skill_id, mentor, config)?;
    learner.skill_ids.push(skill_id.to_string());
    learner.skill_ids.sort();
    learner
        .skill_ranks
        .insert(skill_id.to_string(), Rank::Basic);
    learner.skill_practice.insert(skill_id.to_string(), 0);
    // last_used left missing (0) until practiced
    Ok(())
}

/// Convenience: walk `path` learning every currently learnable skill that `mentor` knows.
///
/// One pass only (not full path flood). Returns skills newly learned.
pub fn learn_from_mentor_pass(
    pack: &ContentPack,
    learner: &mut Profile,
    mentor: &Profile,
    path: &[String],
    config: &LearnConfig,
) -> Result<Vec<String>, LearnError> {
    let learnable = next_learnable_on_path(pack, learner, path)?;
    let mut learned = Vec::new();
    for sid in learnable {
        if !mentor_knows(mentor, &sid) {
            continue;
        }
        // Re-check each time sheet grows
        if can_learn_skill(pack, learner, &sid, Some(mentor), config).is_ok() {
            learn_skill(pack, learner, &sid, Some(mentor), config)?;
            learned.push(sid);
        }
    }
    Ok(learned)
}

/// Techs in the pack that `profile` does **not** unlock yet (sorted).
pub fn techs_not_unlocked_by(pack: &ContentPack, profile: &Profile) -> Vec<String> {
    pack.all_unlockable_techs()
        .into_iter()
        .filter(|t| !pack.profile_unlocks_tech(profile, t))
        .collect()
}

/// Among `candidate_techs`, pick those still rare in `population` (holder fraction &lt; `min_fraction`).
///
/// Useful: “what should newcomers learn to raise the floor?”
pub fn techs_below_majority(
    pack: &ContentPack,
    population: &[&Profile],
    candidate_techs: &[String],
    min_fraction: f64,
) -> Vec<String> {
    let n = population.len();
    if n == 0 {
        return candidate_techs.to_vec();
    }
    let min_f = if min_fraction.is_finite() {
        min_fraction.clamp(0.0, 1.0)
    } else {
        0.80
    };
    let need = ((n as f64) * min_f).ceil() as usize;
    let need = need.max(if min_f > 0.0 { 1 } else { 0 });
    let mut out = Vec::new();
    for tech in candidate_techs {
        let holders = population
            .iter()
            .filter(|p| pack.profile_unlocks_tech(p, tech))
            .count();
        if holders < need {
            out.push(tech.clone());
        }
    }
    out.sort();
    out
}

/// Debug map: tech → mentor overlap of the best mentor in the list.
pub fn best_mentor_overlap_by_tech(
    pack: &ContentPack,
    mentors: &[&Profile],
    techs: &[String],
) -> Result<BTreeMap<String, u32>, LearnError> {
    let mut map = BTreeMap::new();
    for tech in techs {
        let path = tech_skill_path(pack, tech)?;
        let best = rank_mentors_for_path(mentors, &path)
            .into_iter()
            .next()
            .map(|(_, s)| s)
            .unwrap_or(0);
        map.insert(tech.clone(), best);
    }
    Ok(map)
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
    fn unassigned_can_learn_root_skill_solo() {
        let pack = pack();
        let mut learner = mint(
            &pack,
            "NEO",
            7,
            &MintConstraints {
                unassigned: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(learner.is_unassigned());
        assert!(learner.skill_ids.is_empty());

        // Root-ish NEO skill with empty prereqs preferred
        let sid = "skill_gathering_edible_plants";
        assert!(pack.get_skill(sid).is_some());
        learn_skill(
            &pack,
            &mut learner,
            sid,
            None,
            &LearnConfig {
                mentor: MentorPolicy::Optional,
            },
        )
        .unwrap();
        assert!(learner.skill_ids.iter().any(|s| s == sid));
        assert_eq!(learner.skill_ranks.get(sid), Some(&Rank::Basic));
    }

    #[test]
    fn learn_requires_prereqs() {
        let pack = pack();
        let mut learner = mint(
            &pack,
            "NEO",
            8,
            &MintConstraints {
                unassigned: true,
                ..Default::default()
            },
        )
        .unwrap();
        // Bronze weapon path needs earlier skills
        let r = learn_skill(
            &pack,
            &mut learner,
            "skill_bronze_weapon_smithing",
            None,
            &LearnConfig::default(),
        );
        assert!(matches!(r, Err(LearnError::MissingPrerequisites { .. })));
    }

    #[test]
    fn mentor_pass_teaches_learnable_skills() {
        let pack = pack();
        let mentor = mint(
            &pack,
            "BRZ",
            99,
            &MintConstraints {
                occupation_id: Some("job_bronze_smith".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let mut learner = mint(
            &pack,
            "BRZ",
            100,
            &MintConstraints {
                unassigned: true,
                ..Default::default()
            },
        )
        .unwrap();

        let path = tech_skill_path(&pack, "tech_bronze").unwrap();
        assert!(!path.is_empty());
        assert!(mentor_path_overlap(&mentor, &path) > 0);

        // Learner needs prereq chain; multi-pass from mentor
        let mut total = 0;
        for _ in 0..24 {
            let learned = learn_from_mentor_pass(
                &pack,
                &mut learner,
                &mentor,
                &path,
                &LearnConfig {
                    mentor: MentorPolicy::Required,
                },
            )
            .unwrap();
            if learned.is_empty() {
                break;
            }
            total += learned.len();
        }
        assert!(total > 0, "mentor should teach at least one step");
        assert!(
            mentor_path_overlap(&learner, &path) > 0,
            "learner gained path skills"
        );
    }

    #[test]
    fn rank_mentors_prefers_specialist() {
        let pack = pack();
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
        let farmer = mint(
            &pack,
            "NEO",
            2,
            &MintConstraints {
                occupation_id: Some("job_plant_selector".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let path = tech_skill_path(&pack, "tech_bronze").unwrap();
        let ranked = rank_mentors_for_path(&[&farmer, &smith], &path);
        assert_eq!(ranked[0].0, 1, "smith should rank first for bronze path");
        assert!(ranked[0].1 >= ranked[1].1);
    }

    #[test]
    fn techs_below_majority_detects_gap() {
        let pack = pack();
        let neo = mint(
            &pack,
            "NEO",
            3,
            &MintConstraints {
                occupation_id: Some("job_plant_selector".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let techs = vec!["tech_bronze".into()];
        let below = techs_below_majority(&pack, &[&neo, &neo, &neo, &neo, &neo], &techs, 0.80);
        assert!(below.contains(&"tech_bronze".to_string()));
    }
}

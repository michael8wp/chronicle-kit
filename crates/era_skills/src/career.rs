//! Occupation career stages: apprentice entry and qualified (full title).
//!
//! Blank arrivals learn skills, then enter a job when the **core subset** and
//! optional **context tech** gates are met. Full package → advance to
//! [`OccupationStage::Qualified`] (host may label “journeyman” or the job name).
//!
//! Context tech flags are passed as a set (from [`chronicle_join::ContextState`]);
//! this crate does not depend on join.

use crate::content::ContentPack;
use crate::types::{
    OccupationRecord, OccupationStage, Profile, Rank, UNASSIGNED_OCCUPATION,
};
use std::collections::BTreeSet;

/// Errors from career / occupation stage transitions.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CareerError {
    /// Occupation id missing from pack.
    #[error("unknown occupation `{id}`")]
    UnknownOccupation {
        /// Missing id.
        id: String,
    },
    /// Occupation era does not match profile era (soft check).
    #[error("occupation `{job}` era `{job_era}` != profile era `{profile_era}`")]
    EraMismatch {
        /// Job id.
        job: String,
        /// Occupation era.
        job_era: String,
        /// Profile era.
        profile_era: String,
    },
    /// Missing skills for the requested stage.
    #[error("missing skills (need {need:?}): {missing:?}")]
    MissingSkills {
        /// `"apprentice"` or `"qualified"`.
        need: String,
        /// Skill ids not held at min rank.
        missing: Vec<String>,
    },
    /// Context majority floor lacks required tech.
    #[error("context missing tech: {missing:?}")]
    MissingContextTech {
        /// Tech flags not present.
        missing: Vec<String>,
    },
    /// Already holds this job at equal or higher stage.
    #[error("already {stage:?} in `{job}`")]
    AlreadyHeld {
        /// Job id.
        job: String,
        /// Current stage.
        stage: OccupationStage,
    },
    /// Advance requires current apprentice in the same job.
    #[error("not an apprentice in `{job}` (stage={stage:?}, occupation={occupation})")]
    NotApprentice {
        /// Expected job.
        job: String,
        /// Current occupation id.
        occupation: String,
        /// Current stage.
        stage: OccupationStage,
    },
}

/// Min rank for career skill checks (v1: Basic on every required skill).
pub const CAREER_MIN_RANK: Rank = Rank::Basic;

/// Whether profile has every skill in `needed` at ≥ [`CAREER_MIN_RANK`].
pub fn missing_skills(profile: &Profile, needed: &[&str]) -> Vec<String> {
    needed
        .iter()
        .filter(|s| !profile.has_skill_at(s, CAREER_MIN_RANK))
        .map(|s| (*s).to_string())
        .collect()
}

/// Context tech flags missing from `context_techs`.
pub fn missing_context_tech(
    job: &OccupationRecord,
    context_techs: &BTreeSet<String>,
) -> Vec<String> {
    job.requires_context_tech
        .iter()
        .filter(|t| !context_techs.contains(t.as_str()))
        .cloned()
        .collect()
}

/// Check apprentice entry without mutating.
pub fn can_enter_apprentice(
    pack: &ContentPack,
    profile: &Profile,
    occupation_id: &str,
    context_techs: &BTreeSet<String>,
) -> Result<(), CareerError> {
    let job = pack
        .get_occupation(occupation_id)
        .ok_or_else(|| CareerError::UnknownOccupation {
            id: occupation_id.to_string(),
        })?;

    if profile.occupation_id == occupation_id
        && matches!(
            profile.occupation_stage,
            OccupationStage::Apprentice | OccupationStage::Qualified
        )
    {
        return Err(CareerError::AlreadyHeld {
            job: occupation_id.to_string(),
            stage: profile.occupation_stage,
        });
    }

    let tech_miss = missing_context_tech(job, context_techs);
    if !tech_miss.is_empty() {
        return Err(CareerError::MissingContextTech {
            missing: tech_miss,
        });
    }

    let pkg = job.apprentice_package();
    let miss = missing_skills(profile, &pkg);
    if !miss.is_empty() {
        return Err(CareerError::MissingSkills {
            need: "apprentice".into(),
            missing: miss,
        });
    }
    Ok(())
}

/// Enter a job as [`OccupationStage::Apprentice`] (or Qualified if full package already met).
///
/// Sets occupation id, stage, and occupation tags from content. Does not grant skills.
pub fn enter_apprentice(
    pack: &ContentPack,
    profile: &mut Profile,
    occupation_id: &str,
    context_techs: &BTreeSet<String>,
) -> Result<OccupationStage, CareerError> {
    can_enter_apprentice(pack, profile, occupation_id, context_techs)?;
    let job = pack.get_occupation(occupation_id).unwrap();

    // Auto-qualify if full package already held
    let full: Vec<&str> = job.qualified_package().iter().map(|s| s.as_str()).collect();
    let stage = if missing_skills(profile, &full).is_empty() {
        OccupationStage::Qualified
    } else {
        OccupationStage::Apprentice
    };

    apply_occupation(profile, job, stage);
    Ok(stage)
}

/// Check advance from apprentice → qualified.
pub fn can_advance_occupation(
    pack: &ContentPack,
    profile: &Profile,
    context_techs: &BTreeSet<String>,
) -> Result<(), CareerError> {
    if profile.occupation_stage != OccupationStage::Apprentice
        || profile.occupation_id.is_empty()
    {
        return Err(CareerError::NotApprentice {
            job: profile.occupation_id.clone(),
            occupation: profile.occupation_id.clone(),
            stage: profile.occupation_stage,
        });
    }
    let job_id = profile.occupation_id.clone();
    let job = pack
        .get_occupation(&job_id)
        .ok_or_else(|| CareerError::UnknownOccupation { id: job_id.clone() })?;

    let tech_miss = missing_context_tech(job, context_techs);
    if !tech_miss.is_empty() {
        return Err(CareerError::MissingContextTech {
            missing: tech_miss,
        });
    }

    let full: Vec<&str> = job.qualified_package().iter().map(|s| s.as_str()).collect();
    let miss = missing_skills(profile, &full);
    if !miss.is_empty() {
        return Err(CareerError::MissingSkills {
            need: "qualified".into(),
            missing: miss,
        });
    }
    Ok(())
}

/// Advance current apprentice role to [`OccupationStage::Qualified`].
pub fn advance_occupation(
    pack: &ContentPack,
    profile: &mut Profile,
    context_techs: &BTreeSet<String>,
) -> Result<(), CareerError> {
    can_advance_occupation(pack, profile, context_techs)?;
    profile.occupation_stage = OccupationStage::Qualified;
    Ok(())
}

/// Occupation ids in `era` the profile can enter as apprentice (or auto-qualify) under context.
pub fn eligible_occupations(
    pack: &ContentPack,
    profile: &Profile,
    era_id: &str,
    context_techs: &BTreeSet<String>,
) -> Vec<String> {
    let mut out: Vec<String> = pack
        .occupation_ids_for_era(era_id)
        .filter(|id| can_enter_apprentice(pack, profile, id, context_techs).is_ok())
        .map(|s| s.to_string())
        .collect();
    out.sort();
    out
}

/// Drop job title (skills retained). Stage → Unassigned, occupation cleared.
pub fn leave_occupation(profile: &mut Profile) {
    profile.occupation_id = UNASSIGNED_OCCUPATION.into();
    profile.occupation_stage = OccupationStage::Unassigned;
    profile.tags.clear();
}

fn apply_occupation(profile: &mut Profile, job: &OccupationRecord, stage: OccupationStage) {
    profile.occupation_id = job.id.clone();
    profile.occupation_stage = stage;
    let mut tags = job.tags.clone();
    tags.sort();
    tags.dedup();
    profile.tags = tags;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{workspace_data_dir, ContentPack};
    use crate::learn::{learn_from_mentor_pass, tech_skill_path, LearnConfig, MentorPolicy};
    use crate::mint::mint;
    use crate::types::MintConstraints;

    fn pack() -> ContentPack {
        ContentPack::load_dir(workspace_data_dir()).unwrap()
    }

    fn ctx_with(techs: &[&str]) -> BTreeSet<String> {
        techs.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn mint_specialist_is_qualified() {
        let p = mint(
            &pack(),
            "BRZ",
            1,
            &MintConstraints {
                occupation_id: Some("job_bronze_smith".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(p.occupation_id, "job_bronze_smith");
        assert_eq!(p.occupation_stage, OccupationStage::Qualified);
        assert!(!p.is_unassigned());
    }

    #[test]
    fn unassigned_mint_has_unassigned_stage() {
        let p = mint(
            &pack(),
            "NEO",
            2,
            &MintConstraints {
                unassigned: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(p.is_unassigned());
        assert_eq!(p.occupation_stage, OccupationStage::Unassigned);
    }

    #[test]
    fn apprentice_blocked_without_skills() {
        let pack = pack();
        let p = mint(
            &pack,
            "BRZ",
            3,
            &MintConstraints {
                unassigned: true,
                ..Default::default()
            },
        )
        .unwrap();
        let ctx = ctx_with(&["tech_copper_smelting", "tech_bronze"]);
        let err = can_enter_apprentice(&pack, &p, "job_bronze_smith", &ctx).unwrap_err();
        assert!(matches!(err, CareerError::MissingSkills { .. }));
    }

    #[test]
    fn apprentice_blocked_without_context_tech() {
        let pack = pack();
        let mentor = mint(
            &pack,
            "BRZ",
            10,
            &MintConstraints {
                occupation_id: Some("job_bronze_smith".into()),
                ..Default::default()
            },
        )
        .unwrap();
        // Learner with copper skill via mentor path but empty context
        let mut learner = mint(
            &pack,
            "BRZ",
            11,
            &MintConstraints {
                unassigned: true,
                ..Default::default()
            },
        )
        .unwrap();
        let path = tech_skill_path(&pack, "tech_bronze").unwrap();
        for _ in 0..32 {
            let _ = learn_from_mentor_pass(
                &pack,
                &mut learner,
                &mentor,
                &path,
                &LearnConfig {
                    mentor: MentorPolicy::Required,
                },
            );
        }
        let empty = BTreeSet::new();
        // May fail skills or tech; if skills ok, tech must fail for jobs with requires_context_tech
        let job = pack.get_occupation("job_bronze_smith").unwrap();
        if !job.requires_context_tech.is_empty()
            && missing_skills(
                &learner,
                &job.apprentice_package(),
            )
            .is_empty()
        {
            let err = can_enter_apprentice(&pack, &learner, "job_bronze_smith", &empty).unwrap_err();
            assert!(matches!(err, CareerError::MissingContextTech { .. }));
        }
    }

    #[test]
    fn learn_then_apprentice_then_advance() {
        let pack = pack();
        let mentor = mint(
            &pack,
            "NEO",
            20,
            &MintConstraints {
                occupation_id: Some("job_land_steward_generalist".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let mut learner = mint(
            &pack,
            "NEO",
            21,
            &MintConstraints {
                unassigned: true,
                ..Default::default()
            },
        )
        .unwrap();
        let job = pack.get_occupation("job_land_steward_generalist").unwrap();
        let path_skills: Vec<String> = {
            let mut s: BTreeSet<String> = BTreeSet::new();
            for sid in job.qualified_package() {
                s.insert(sid.clone());
                if let Some(sk) = pack.get_skill(sid) {
                    for p in &sk.prerequisites {
                        s.insert(p.clone());
                    }
                }
            }
            // also apprentice package
            for sid in job.apprentice_package() {
                s.insert(sid.to_string());
            }
            s.into_iter().collect()
        };

        // Teach everything mentor has that learner needs
        for _ in 0..40 {
            let learned = learn_from_mentor_pass(
                &pack,
                &mut learner,
                &mentor,
                &path_skills,
                &LearnConfig {
                    mentor: MentorPolicy::Required,
                },
            )
            .unwrap();
            if learned.is_empty() {
                break;
            }
        }

        let ctx = BTreeSet::new(); // land steward has no tech req by default
        let stage =
            enter_apprentice(&pack, &mut learner, "job_land_steward_generalist", &ctx).unwrap();
        assert!(matches!(
            stage,
            OccupationStage::Apprentice | OccupationStage::Qualified
        ));
        assert_eq!(learner.occupation_id, "job_land_steward_generalist");

        if learner.occupation_stage == OccupationStage::Apprentice {
            // Grant remaining full package skills from mentor if needed
            for _ in 0..40 {
                let _ = learn_from_mentor_pass(
                    &pack,
                    &mut learner,
                    &mentor,
                    &path_skills,
                    &LearnConfig {
                        mentor: MentorPolicy::Required,
                    },
                );
            }
            advance_occupation(&pack, &mut learner, &ctx).unwrap();
        }
        assert_eq!(learner.occupation_stage, OccupationStage::Qualified);
    }

    #[test]
    fn eligible_lists_jobs_when_ready() {
        let pack = pack();
        let p = mint(
            &pack,
            "NEO",
            30,
            &MintConstraints {
                occupation_id: Some("job_plant_selector".into()),
                ..Default::default()
            },
        )
        .unwrap();
        // Qualified plant selector can re-enter only if not already held — already held → empty or other jobs
        let ctx = BTreeSet::new();
        let elig = eligible_occupations(&pack, &p, "NEO", &ctx);
        assert!(
            !elig.iter().any(|j| j == "job_plant_selector"),
            "already held job should not be eligible to re-enter"
        );
    }
}

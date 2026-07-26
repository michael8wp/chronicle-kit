//! Deterministic identity mint (ChaCha8Rng, seed-only).

use crate::content::ContentPack;
use crate::error::MintError;
use crate::types::{MintConstraints, Profile, ProfileProvenance, Rank};
use rand::Rng;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeMap, BTreeSet};

/// Mint a [`Profile`] from content + era + seed + constraints.
///
/// Algorithm is normative (design doc): uniform occupation pick after filters,
/// fail-closed skill prereq closure, all ranks [`Rank::Basic`].
pub fn mint(
    pack: &ContentPack,
    era_id: &str,
    seed: u64,
    constraints: &MintConstraints,
) -> Result<Profile, MintError> {
    // 1. era
    if pack.get_era(era_id).is_none() {
        return Err(MintError::UnknownEra {
            id: era_id.to_string(),
        });
    }

    // 2. eligible occupations
    let mut eligible: Vec<&crate::types::OccupationRecord> = pack
        .occupation_ids_for_era(era_id)
        .filter_map(|id| pack.get_occupation(id))
        .collect();

    if let Some(ref want) = constraints.occupation_id {
        eligible.retain(|o| o.id == *want);
    }

    if !constraints.required_skill_ids.is_empty() {
        eligible.retain(|o| {
            constraints
                .required_skill_ids
                .iter()
                .all(|req| o.skill_ids.iter().any(|s| s == req))
        });
    }

    if !constraints.forbidden_skill_ids.is_empty() {
        eligible.retain(|o| {
            constraints
                .forbidden_skill_ids
                .iter()
                .all(|f| !o.skill_ids.iter().any(|s| s == f))
        });
    }

    // sort by id ASC (occupation_ids_for_era is already sorted, but be explicit)
    eligible.sort_by(|a, b| a.id.cmp(&b.id));

    if eligible.is_empty() {
        return Err(MintError::NoEligibleOccupation {
            era_id: era_id.to_string(),
        });
    }

    // 3. pick
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let idx = rng.gen_range(0..eligible.len());
    let occ = eligible[idx];

    // 4. skill closure
    let closure = skill_prereq_closure(pack, &occ.skill_ids)?;

    // 5. post-pick constraints on full closure
    for f in &constraints.forbidden_skill_ids {
        if closure.contains(f) {
            return Err(MintError::ForbiddenSkill { id: f.clone() });
        }
    }
    for r in &constraints.required_skill_ids {
        if !closure.contains(r) {
            return Err(MintError::RequiredSkillMissing { id: r.clone() });
        }
    }

    // 6. ranks all Basic
    let mut skill_ids: Vec<String> = closure.iter().cloned().collect();
    skill_ids.sort();
    let mut skill_ranks = BTreeMap::new();
    for sid in &skill_ids {
        skill_ranks.insert(sid.clone(), Rank::Basic);
    }

    // 7. tags
    let mut tags = occ.tags.clone();
    tags.sort();
    tags.dedup();

    // 8. profile
    let cv = pack.content_version().to_string();
    Ok(Profile {
        era_id: era_id.to_string(),
        occupation_id: occ.id.clone(),
        skill_ids,
        skill_ranks,
        tags,
        seed,
        content_version: cv.clone(),
        provenance: ProfileProvenance {
            kind: "mint".into(),
            minted_at: None,
            content_version: cv,
        },
    })
}

/// Fail-closed BFS/DFS over prerequisites; worklist always pops min id.
fn skill_prereq_closure(
    pack: &ContentPack,
    start: &[String],
) -> Result<BTreeSet<String>, MintError> {
    let mut closure: BTreeSet<String> = BTreeSet::new();
    let mut work: BTreeSet<String> = BTreeSet::new();

    for sid in start {
        if pack.get_skill(sid).is_none() {
            return Err(MintError::MissingSkill { id: sid.clone() });
        }
        work.insert(sid.clone());
    }

    // Cycle guard: visiting set for active path is overkill if pack validated;
    // still bound iterations.
    let max_steps = pack.skill_count().saturating_mul(4).max(16);
    let mut steps = 0usize;

    while let Some(s) = work.iter().next().cloned() {
        work.remove(&s);
        if !closure.insert(s.clone()) {
            continue;
        }
        steps += 1;
        if steps > max_steps {
            return Err(MintError::Cycle { id: s });
        }
        let skill = pack
            .get_skill(&s)
            .ok_or_else(|| MintError::MissingSkill { id: s.clone() })?;
        let mut prereqs = skill.prerequisites.clone();
        prereqs.sort();
        for p in prereqs {
            if pack.get_skill(&p).is_none() {
                return Err(MintError::MissingSkill { id: p });
            }
            if !closure.contains(&p) {
                work.insert(p);
            }
        }
    }

    Ok(closure)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{workspace_data_dir, ContentPack};

    fn pack() -> ContentPack {
        ContentPack::load_dir(workspace_data_dir()).expect("load pack")
    }

    #[test]
    fn mint_seed_stable() {
        let p = pack();
        let c = MintConstraints::default();
        let a = mint(&p, "NEO", 42, &c).unwrap();
        let b = mint(&p, "NEO", 42, &c).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.seed, 42);
        assert_eq!(a.provenance.kind, "mint");
        assert!(a.provenance.minted_at.is_none());
        assert!(a.skill_ranks.values().all(|r| *r == Rank::Basic));
        // skill_ids sorted
        let mut sorted = a.skill_ids.clone();
        sorted.sort();
        assert_eq!(a.skill_ids, sorted);
    }

    #[test]
    fn mint_different_seeds_may_differ() {
        let p = pack();
        let c = MintConstraints::default();
        let a = mint(&p, "NEO", 1, &c).unwrap();
        let b = mint(&p, "NEO", 2, &c).unwrap();
        // With 5 jobs, likely different but not guaranteed for all pairs;
        // at least both succeed and are well-formed.
        assert!(!a.occupation_id.is_empty());
        assert!(!b.occupation_id.is_empty());
    }

    #[test]
    fn mint_force_occupation() {
        let p = pack();
        let c = MintConstraints {
            occupation_id: Some("job_plant_selector".into()),
            ..Default::default()
        };
        let prof = mint(&p, "NEO", 999, &c).unwrap();
        assert_eq!(prof.occupation_id, "job_plant_selector");
        // closure includes cultivation + gathering prereq
        assert!(prof
            .skill_ids
            .iter()
            .any(|s| s == "skill_early_plant_cultivation"));
        assert!(prof
            .skill_ids
            .iter()
            .any(|s| s == "skill_gathering_edible_plants"));
    }

    #[test]
    fn mint_required_skill_direct_only() {
        let p = pack();
        // gathering is only a prereq for some jobs, not always direct on occupation
        // Require skill only on occupations that list it directly — none do in seed.
        // So required gathering should yield no eligible if no job lists it directly.
        let c = MintConstraints {
            required_skill_ids: vec!["skill_gathering_edible_plants".into()],
            ..Default::default()
        };
        let err = mint(&p, "NEO", 1, &c).unwrap_err();
        assert!(matches!(err, MintError::NoEligibleOccupation { .. }));
    }

    #[test]
    fn mint_required_skill_on_land_steward() {
        let p = pack();
        let c = MintConstraints {
            required_skill_ids: vec!["skill_root_digger".into()],
            ..Default::default()
        };
        // Only land steward and tuber specialist have root digger directly
        let prof = mint(&p, "NEO", 0, &c).unwrap();
        assert!(
            prof.occupation_id == "job_land_steward_generalist"
                || prof.occupation_id == "job_tuber_and_root_specialist"
        );
        assert!(prof.skill_ids.iter().any(|s| s == "skill_root_digger"));
    }

    #[test]
    fn mint_forbidden_skill() {
        let p = pack();
        let c = MintConstraints {
            occupation_id: Some("job_plant_selector".into()),
            forbidden_skill_ids: vec!["skill_early_plant_cultivation".into()],
            ..Default::default()
        };
        // Pre-pick: plant selector has cultivation direct → not eligible
        let err = mint(&p, "NEO", 1, &c).unwrap_err();
        assert!(matches!(err, MintError::NoEligibleOccupation { .. }));
    }

    #[test]
    fn mint_unknown_era() {
        let p = pack();
        let err = mint(&p, "NOPE", 1, &MintConstraints::default()).unwrap_err();
        assert!(matches!(err, MintError::UnknownEra { .. }));
    }

    #[test]
    fn land_steward_closure_includes_hunting_and_gathering() {
        let p = pack();
        let c = MintConstraints {
            occupation_id: Some("job_land_steward_generalist".into()),
            ..Default::default()
        };
        let prof = mint(&p, "NEO", 7, &c).unwrap();
        // cultivation → gathering; domestication → hunting; root digger → gathering
        assert!(prof
            .skill_ids
            .iter()
            .any(|s| s == "skill_gathering_edible_plants"));
        assert!(prof
            .skill_ids
            .iter()
            .any(|s| s == "skill_hunting_small_game"));
    }
}

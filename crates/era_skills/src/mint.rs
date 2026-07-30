//! Deterministic identity mint (ChaCha8Rng, seed-only).
//!
//! Mint depth (beyond occupation + prereq closure):
//! - weighted interlink extras (uses `assign_weight_hint`)
//! - per-skill rank rolls (basic / intermediate / advanced)
//! - optional `max_skills` caps how many interlink extras are attempted
//! - optional [`Heritage`] bias (interlink affinity, rank floors, tag bias)

use crate::content::ContentPack;
use crate::error::MintError;
use crate::types::{
    Heritage, MintConstraints, OccupationStage, Profile, ProfileProvenance, Rank,
    UNASSIGNED_OCCUPATION,
};
use rand::Rng;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeMap, BTreeSet};

/// Hard cap on interlink extras sampled per mint (before prereq expansion).
const MAX_INTERLINK_EXTRAS: usize = 3;

/// Default weight when a skill has no `assign_weight_hint`.
const DEFAULT_ASSIGN_WEIGHT: f64 = 0.1;

/// Mint a [`Profile`] with no heritage bias (orphan path).
///
/// Equivalent to [`mint_with_heritage`] with `heritage: None`.
pub fn mint(
    pack: &ContentPack,
    era_id: &str,
    seed: u64,
    constraints: &MintConstraints,
) -> Result<Profile, MintError> {
    mint_with_heritage(pack, era_id, seed, constraints, None)
}

/// **PC / stranger default:** unemployed arrival (empty skills, no job).
///
/// Host should attach community membership as traveler, then let the agent
/// learn into the **local** economy. Prefer this over occupational mint for players.
pub fn mint_arrival(
    pack: &ContentPack,
    era_id: &str,
    seed: u64,
) -> Result<Profile, MintError> {
    mint(
        pack,
        era_id,
        seed,
        &MintConstraints {
            unassigned: true,
            ..Default::default()
        },
    )
}

/// **PC arrival with heritage bias** (still unemployed).
pub fn mint_arrival_with_heritage(
    pack: &ContentPack,
    era_id: &str,
    seed: u64,
    heritage: Option<&Heritage>,
) -> Result<Profile, MintError> {
    mint_with_heritage(
        pack,
        era_id,
        seed,
        &MintConstraints {
            unassigned: true,
            ..Default::default()
        },
        heritage,
    )
}

/// **Background NPC** for filling local economy / density (occupational mint).
///
/// Use for residents that should already hold jobs. Not the default PC path.
pub fn mint_background(
    pack: &ContentPack,
    era_id: &str,
    seed: u64,
    constraints: &MintConstraints,
) -> Result<Profile, MintError> {
    let mut c = constraints.clone();
    c.unassigned = false;
    mint(pack, era_id, seed, &c)
}

/// Background occupational mint with an optional place-influence weight map.
///
/// `occupation_weights` keys are occupation ids; missing keys default to 1.0.
/// Absence of the map (or all-neutral weights) preserves uniform / heritage-only pick.
/// Compose with heritage via multiply: `final_w = heritage_w × place_w`.
pub fn mint_background_weighted(
    pack: &ContentPack,
    era_id: &str,
    seed: u64,
    constraints: &MintConstraints,
    occupation_weights: Option<&BTreeMap<String, f64>>,
) -> Result<Profile, MintError> {
    let mut c = constraints.clone();
    c.unassigned = false;
    mint_with_heritage_and_weights(pack, era_id, seed, &c, None, occupation_weights)
}

/// Mint a [`Profile`], optionally applying submerged [`Heritage`] bias.
///
/// Normative algorithm: design doc § mint + heritage. Occupation pick is uniform
/// unless tag bias applies; skill set is prereq closure plus interlink extras;
/// ranks are rolled then raised to heritage floors when present.
pub fn mint_with_heritage(
    pack: &ContentPack,
    era_id: &str,
    seed: u64,
    constraints: &MintConstraints,
    heritage: Option<&Heritage>,
) -> Result<Profile, MintError> {
    mint_with_heritage_and_weights(pack, era_id, seed, constraints, heritage, None)
}

/// Mint with optional heritage bias and optional external occupation weights.
///
/// External weights are place/resource priors supplied by the host or join layer
/// (see `occupation_influence_weights` in `chronicle_join`). Core never computes them.
pub fn mint_with_heritage_and_weights(
    pack: &ContentPack,
    era_id: &str,
    seed: u64,
    constraints: &MintConstraints,
    heritage: Option<&Heritage>,
    occupation_weights: Option<&BTreeMap<String, f64>>,
) -> Result<Profile, MintError> {
    let strength = heritage.map(|h| h.strength_clamped()).unwrap_or(0.0);
    let heritage = heritage.filter(|h| !h.is_inert());

    // 1. era
    if pack.get_era(era_id).is_none() {
        return Err(MintError::UnknownEra {
            id: era_id.to_string(),
        });
    }

    // 1b. unassigned: no occupation, empty skill sheet (learn into the world later)
    if constraints.unassigned {
        if constraints.occupation_id.is_some() {
            return Err(MintError::UnassignedWithOccupation);
        }
        let cv = pack.content_version().to_string();
        let kind = if heritage.is_some() {
            "mint_unassigned_heritage"
        } else {
            "mint_unassigned"
        };
        return Ok(Profile {
            era_id: era_id.to_string(),
            occupation_id: UNASSIGNED_OCCUPATION.into(),
            occupation_stage: OccupationStage::Unassigned,
            skill_ids: Vec::new(),
            skill_ranks: BTreeMap::new(),
            skill_last_used: BTreeMap::new(),
            skill_practice: BTreeMap::new(),
            tags: Vec::new(),
            community_memberships: BTreeMap::new(),
            active_community_id: None,
            seed,
            content_version: cv.clone(),
            provenance: ProfileProvenance {
                kind: kind.into(),
                minted_at: None,
                content_version: cv,
            },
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

    eligible.sort_by(|a, b| a.id.cmp(&b.id));

    if eligible.is_empty() {
        return Err(MintError::NoEligibleOccupation {
            era_id: era_id.to_string(),
        });
    }

    // 3. pick occupation (uniform, heritage tag bias, and/or external place weights)
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let idx = pick_occupation_index(
        &eligible,
        heritage,
        strength,
        occupation_weights,
        &mut rng,
    );
    let occ = eligible[idx];

    // 4. core skill closure
    let core = skill_prereq_closure(pack, &occ.skill_ids)?;

    // 5. post-pick constraints on core
    for f in &constraints.forbidden_skill_ids {
        if core.contains(f) {
            return Err(MintError::ForbiddenSkill { id: f.clone() });
        }
    }
    for r in &constraints.required_skill_ids {
        if !core.contains(r) {
            return Err(MintError::RequiredSkillMissing { id: r.clone() });
        }
    }

    let direct: BTreeSet<String> = occ.skill_ids.iter().cloned().collect();

    // 6. interlink extras (mint depth + heritage affinity / slot split)
    let mut skills = core.clone();
    let extras =
        sample_interlink_extras(pack, era_id, &core, constraints, heritage, strength, &mut rng)?;
    for extra in &extras {
        let expanded = skill_prereq_closure(pack, std::slice::from_ref(extra))?;
        for f in &constraints.forbidden_skill_ids {
            if expanded.contains(f) {
                return Err(MintError::ForbiddenSkill { id: f.clone() });
            }
        }
        skills.extend(expanded);
    }

    // 7. ranks (skill_id ASC) then heritage floors
    let mut skill_ids: Vec<String> = skills.iter().cloned().collect();
    skill_ids.sort();
    let mut skill_ranks = BTreeMap::new();
    for sid in &skill_ids {
        let band = rank_band(sid, &direct, &core);
        let mut rank = roll_rank(&mut rng, band);
        if let Some(h) = heritage {
            if let Some(floor) = h.rank_floor.get(sid) {
                if *floor > rank {
                    rank = *floor;
                }
            }
        }
        skill_ranks.insert(sid.clone(), rank);
    }

    // 8. tags
    let mut tags = occ.tags.clone();
    tags.sort();
    tags.dedup();

    // 9. profile
    let cv = pack.content_version().to_string();
    let kind = if heritage.is_some() {
        "mint_heritage"
    } else {
        "mint"
    };
    Ok(Profile {
        era_id: era_id.to_string(),
        occupation_id: occ.id.clone(),
        // Occupational mint grants the full package → titled specialist.
        occupation_stage: OccupationStage::Qualified,
        skill_ids,
        skill_ranks,
        skill_last_used: BTreeMap::new(),
        skill_practice: BTreeMap::new(),
        tags,
        community_memberships: BTreeMap::new(),
        active_community_id: None,
        seed,
        content_version: cv.clone(),
        provenance: ProfileProvenance {
            kind: kind.into(),
            minted_at: None,
            content_version: cv,
        },
    })
}

fn pick_occupation_index(
    eligible: &[&crate::types::OccupationRecord],
    heritage: Option<&Heritage>,
    strength: f64,
    occupation_weights: Option<&BTreeMap<String, f64>>,
    rng: &mut ChaCha8Rng,
) -> usize {
    if eligible.len() == 1 {
        return 0;
    }

    let use_heritage = heritage
        .map(|h| !h.tag_bias.is_empty() && strength > 0.0)
        .unwrap_or(false);
    // Any non-empty map engages place weights (missing ids default to 1.0).
    let use_place = occupation_weights.map(|m| !m.is_empty()).unwrap_or(false);

    if !use_heritage && !use_place {
        return rng.gen_range(0..eligible.len());
    }

    let mut weights: Vec<(usize, f64)> = Vec::with_capacity(eligible.len());
    for (i, occ) in eligible.iter().enumerate() {
        let mut heritage_w = 1.0_f64;
        if use_heritage {
            if let Some(h) = heritage {
                for tag in &occ.tags {
                    if let Some(b) = h.tag_bias.get(tag) {
                        if b.is_finite() && *b > 0.0 {
                            heritage_w += *b * strength;
                        }
                    }
                }
            }
        }
        let place_w = occupation_weights
            .and_then(|m| m.get(&occ.id).copied())
            .filter(|w| w.is_finite() && *w >= 0.0)
            .unwrap_or(1.0);
        let w = (heritage_w * place_w).max(0.0);
        weights.push((i, if w > 0.0 { w } else { 0.0 }));
    }
    // If all weights collapsed to zero, fall back to uniform.
    if weights.iter().all(|(_, w)| *w <= 0.0) {
        return rng.gen_range(0..eligible.len());
    }
    let pool: Vec<(String, f64)> = weights
        .iter()
        .map(|(i, w)| (i.to_string(), *w))
        .collect();
    let pick = weighted_index(rng, &pool);
    weights[pick].0
}

/// Which rank distribution to use for a skill on this profile.
#[derive(Debug, Clone, Copy)]
enum RankBand {
    /// Occupation direct skill_ids — strongest emphasis.
    Direct,
    /// In core closure but not direct (typical prereqs).
    CoreSupport,
    /// Interlink extras and their prereqs.
    Extra,
}

fn rank_band(sid: &str, direct: &BTreeSet<String>, core: &BTreeSet<String>) -> RankBand {
    if direct.contains(sid) {
        RankBand::Direct
    } else if core.contains(sid) {
        RankBand::CoreSupport
    } else {
        RankBand::Extra
    }
}

/// Roll one rank. Cumulative thresholds on `rng.gen::<f64>()` in [0, 1).
fn roll_rank(rng: &mut ChaCha8Rng, band: RankBand) -> Rank {
    let (p_basic, p_inter) = match band {
        RankBand::Direct => (0.50, 0.85),
        RankBand::CoreSupport => (0.70, 0.95),
        RankBand::Extra => (0.60, 0.90),
    };
    let u: f64 = rng.gen();
    if u < p_basic {
        Rank::Basic
    } else if u < p_inter {
        Rank::Intermediate
    } else {
        Rank::Advanced
    }
}

/// Interlink extras with optional heritage affinity and slot split.
///
/// After choosing `n_extra`:
/// - `inherited_n = floor(n_extra * strength)` picks use affinity-boosted weights
///   (affinity-bearing candidates only when any exist; else full pool).
/// - remaining picks use **base** weights only (room for non-inherited noise).
fn sample_interlink_extras(
    pack: &ContentPack,
    era_id: &str,
    core: &BTreeSet<String>,
    constraints: &MintConstraints,
    heritage: Option<&Heritage>,
    strength: f64,
    rng: &mut ChaCha8Rng,
) -> Result<Vec<String>, MintError> {
    let forbidden: BTreeSet<&str> = constraints
        .forbidden_skill_ids
        .iter()
        .map(|s| s.as_str())
        .collect();

    let mut candidates: BTreeSet<String> = BTreeSet::new();
    for sid in core {
        let Some(skill) = pack.get_skill(sid) else {
            return Err(MintError::MissingSkill { id: sid.clone() });
        };
        for link in &skill.interlinks {
            if core.contains(link) || candidates.contains(link) {
                continue;
            }
            if forbidden.contains(link.as_str()) {
                continue;
            }
            let Some(linked) = pack.get_skill(link) else {
                continue;
            };
            if linked.era != era_id {
                continue;
            }
            candidates.insert(link.clone());
        }
    }

    if candidates.is_empty() {
        return Ok(Vec::new());
    }

    let base_weight = |id: &str| -> f64 {
        pack.get_skill(id)
            .and_then(|s| s.simulation.as_ref())
            .and_then(|sim| sim.assign_weight_hint)
            .filter(|w| w.is_finite() && *w > 0.0)
            .unwrap_or(DEFAULT_ASSIGN_WEIGHT)
    };

    let affinity_of = |id: &str| -> f64 {
        heritage
            .and_then(|h| h.interlink_affinity.get(id).copied())
            .filter(|a| a.is_finite() && *a > 0.0)
            .unwrap_or(0.0)
    };

    let mut pool: Vec<(String, f64)> = candidates
        .into_iter()
        .map(|id| {
            let w = base_weight(&id);
            (id, w)
        })
        .collect();
    pool.sort_by(|a, b| a.0.cmp(&b.0));

    let mut max_extras = MAX_INTERLINK_EXTRAS.min(pool.len());
    if let Some(max_skills) = constraints.max_skills {
        let room = max_skills.saturating_sub(core.len());
        max_extras = max_extras.min(room);
    }

    if max_extras == 0 {
        return Ok(Vec::new());
    }

    let n_extra = rng.gen_range(0..=max_extras);
    let inherited_n = ((n_extra as f64) * strength).floor() as usize;
    let inherited_n = inherited_n.min(n_extra);

    let mut picked = Vec::with_capacity(n_extra);

    // Inherited-biased slots
    for _ in 0..inherited_n {
        if pool.is_empty() {
            break;
        }
        let affinity_pool: Vec<(String, f64)> = pool
            .iter()
            .filter(|(id, _)| affinity_of(id) > 0.0)
            .map(|(id, w)| {
                let a = affinity_of(id);
                (id.clone(), *w * (1.0 + a * strength))
            })
            .collect();
        let use_pool = if affinity_pool.is_empty() {
            // Fall back: boost all with strength as mild noise only via base weights
            pool.iter()
                .map(|(id, w)| (id.clone(), *w))
                .collect::<Vec<_>>()
        } else {
            affinity_pool
        };
        let idx_in_use = weighted_index(rng, &use_pool);
        let chosen_id = use_pool[idx_in_use].0.clone();
        if let Some(pos) = pool.iter().position(|(id, _)| id == &chosen_id) {
            pool.remove(pos);
        }
        picked.push(chosen_id);
    }

    // Random (base weight only) slots — headroom for non-clone outcomes
    let random_n = n_extra.saturating_sub(picked.len());
    for _ in 0..random_n {
        if pool.is_empty() {
            break;
        }
        let idx = weighted_index(rng, &pool);
        let (id, _) = pool.remove(idx);
        picked.push(id);
    }

    Ok(picked)
}

/// Weighted index into `pool` (weights must be > 0). Uses one `gen::<f64>()`.
fn weighted_index(rng: &mut ChaCha8Rng, pool: &[(String, f64)]) -> usize {
    let total: f64 = pool.iter().map(|(_, w)| *w).sum();
    if total <= 0.0 || !total.is_finite() {
        return pool.len().saturating_sub(1);
    }
    let mut r: f64 = rng.gen::<f64>() * total;
    for (i, (_, w)) in pool.iter().enumerate() {
        r -= *w;
        if r <= 0.0 {
            return i;
        }
    }
    pool.len() - 1
}

/// Fail-closed BFS over prerequisites; worklist always pops min id.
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
        assert_eq!(a.skill_ranks.len(), a.skill_ids.len());
        for sid in &a.skill_ids {
            assert!(a.skill_ranks.contains_key(sid));
        }
        let mut sorted = a.skill_ids.clone();
        sorted.sort();
        assert_eq!(a.skill_ids, sorted);
    }

    #[test]
    fn mint_none_heritage_matches_mint() {
        let p = pack();
        let c = MintConstraints::default();
        let a = mint(&p, "NEO", 42, &c).unwrap();
        let b = mint_with_heritage(&p, "NEO", 42, &c, None).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn mint_external_weights_force_single_job() {
        let p = pack();
        let c = MintConstraints::default();
        let mut weights = BTreeMap::new();
        // Near-zero for everyone we list; heavy on shelter builder.
        for id in p.occupation_ids_for_era("NEO") {
            weights.insert(id.to_string(), 0.0001);
        }
        weights.insert("job_shelter_builder".into(), 1000.0);
        let profile = mint_background_weighted(&p, "NEO", 7, &c, Some(&weights)).unwrap();
        assert_eq!(profile.occupation_id, "job_shelter_builder");
    }

    #[test]
    fn mint_without_weight_map_matches_background() {
        let p = pack();
        let c = MintConstraints::default();
        let a = mint_background(&p, "NEO", 11, &c).unwrap();
        let b = mint_background_weighted(&p, "NEO", 11, &c, None).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn mint_ranks_not_all_forced_basic() {
        let p = pack();
        let c = MintConstraints::default();
        let mut saw_non_basic = false;
        for seed in 0..64u64 {
            let prof = mint(&p, "NEO", seed, &c).unwrap();
            if prof.skill_ranks.values().any(|r| *r != Rank::Basic) {
                saw_non_basic = true;
                break;
            }
        }
        assert!(saw_non_basic, "expected some Intermediate/Advanced ranks");
    }

    #[test]
    fn mint_same_occupation_different_seeds_can_differ() {
        let p = pack();
        let c = MintConstraints {
            occupation_id: Some("job_shelter_builder".into()),
            ..Default::default()
        };
        let mut profiles = Vec::new();
        for seed in 0..32u64 {
            profiles.push(mint(&p, "NEO", seed, &c).unwrap());
        }
        let first = &profiles[0];
        let any_diff = profiles.iter().any(|pr| {
            pr.skill_ids != first.skill_ids || pr.skill_ranks != first.skill_ranks
        });
        assert!(any_diff);
        for pr in &profiles {
            assert_eq!(pr.occupation_id, "job_shelter_builder");
            assert!(pr
                .skill_ids
                .iter()
                .any(|s| s == "skill_earthen_shelter_building"));
        }
    }

    #[test]
    fn max_skills_can_block_extras() {
        let p = pack();
        let c = MintConstraints {
            occupation_id: Some("job_plant_selector".into()),
            max_skills: Some(2),
            ..Default::default()
        };
        let prof = mint(&p, "NEO", 42, &c).unwrap();
        assert_eq!(prof.skill_ids.len(), 2);
    }

    #[test]
    fn mint_different_seeds_may_differ() {
        let p = pack();
        let c = MintConstraints::default();
        let a = mint(&p, "NEO", 1, &c).unwrap();
        let b = mint(&p, "NEO", 2, &c).unwrap();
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
        assert!(prof
            .skill_ids
            .iter()
            .any(|s| s == "skill_early_plant_cultivation"));
    }

    #[test]
    fn mint_required_skill_direct_only() {
        let p = pack();
        // Eligibility uses DIRECT occupation.skill_ids only — polishing is never a job core.
        let c = MintConstraints {
            required_skill_ids: vec!["skill_bone_tool_polishing".into()],
            ..Default::default()
        };
        let err = mint(&p, "NEO", 1, &c).unwrap_err();
        assert!(matches!(err, MintError::NoEligibleOccupation { .. }));
        // Forager has gathering as direct skill → eligible.
        let c2 = MintConstraints {
            required_skill_ids: vec!["skill_gathering_edible_plants".into()],
            ..Default::default()
        };
        let prof = mint(&p, "NEO", 1, &c2).unwrap();
        assert_eq!(prof.occupation_id, "job_forager_scout");
    }

    #[test]
    fn mint_required_skill_on_land_steward() {
        let p = pack();
        let c = MintConstraints {
            required_skill_ids: vec!["skill_root_digger".into()],
            ..Default::default()
        };
        let prof = mint(&p, "NEO", 0, &c).unwrap();
        assert!(
            prof.occupation_id == "job_land_steward_generalist"
                || prof.occupation_id == "job_tuber_and_root_specialist"
        );
    }

    #[test]
    fn mint_forbidden_skill() {
        let p = pack();
        let c = MintConstraints {
            occupation_id: Some("job_plant_selector".into()),
            forbidden_skill_ids: vec!["skill_early_plant_cultivation".into()],
            ..Default::default()
        };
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
        assert!(prof
            .skill_ids
            .iter()
            .any(|s| s == "skill_gathering_edible_plants"));
        assert!(prof
            .skill_ids
            .iter()
            .any(|s| s == "skill_hunting_small_game"));
    }

    #[test]
    fn mint_brz_bronze_smith_pulls_neo_prereqs() {
        let p = pack();
        let c = MintConstraints {
            occupation_id: Some("job_bronze_smith".into()),
            ..Default::default()
        };
        let prof = mint(&p, "BRZ", 1, &c).unwrap();
        assert_eq!(prof.era_id, "BRZ");
        assert!(prof
            .skill_ids
            .iter()
            .any(|s| s == "skill_bronze_weapon_smithing"));
        // NEO roots via prereq chain
        assert!(prof
            .skill_ids
            .iter()
            .any(|s| s == "skill_hearth_and_fire_tending"));
        assert!(prof
            .skill_ids
            .iter()
            .any(|s| s == "skill_clay_and_earth_working"));
    }
}

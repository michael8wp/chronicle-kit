//! Heritage bias: derive from parents and apply via [`crate::mint::mint_with_heritage`].
//!
//! Submerged mechanics — no player-facing meters. See design heritage section.

use crate::content::ContentPack;
use crate::error::MintError;
use crate::mint::mint_with_heritage;
use crate::types::{
    Heritage, HeritageProvenance, MintConstraints, Profile, Rank,
};
use rand::Rng;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;

/// Default probability a parent skill contributes affinity when deriving heritage.
pub const DEFAULT_RETAIN_PROBABILITY: f64 = 0.55;

/// Affinity mass contributed by a retained parent rank.
pub fn affinity_from_rank(rank: Rank) -> f64 {
    match rank {
        Rank::Basic => 0.5,
        Rank::Intermediate => 1.0,
        Rank::Advanced => 1.5,
    }
}

/// One step down for rank floors (Advanced→Intermediate→Basic; Basic stays).
fn demote_rank(rank: Rank) -> Rank {
    match rank {
        Rank::Advanced => Rank::Intermediate,
        Rank::Intermediate => Rank::Basic,
        Rank::Basic => Rank::Basic,
    }
}

/// Build a compact [`Heritage`] from a parent profile via retention rolls.
///
/// - Skills are considered in **id ASC** order (deterministic).
/// - Each skill is kept with probability `retain_probability` (clamped to \[0, 1\]).
/// - Kept skills get affinity from parent rank; rank floor is parent rank demoted one step.
/// - Tag bias copies parent tags at weight `1.0` each.
/// - Does **not** copy the full skill list onto the child.
///
/// `retention_seed` is independent of the child's mint seed so hosts can vary
/// retention noise without changing mint RNG streams.
pub fn derive_heritage(
    parent: &Profile,
    retention_seed: u64,
    retain_probability: f64,
    inherit_strength: f64,
) -> Heritage {
    let retain_p = if retain_probability.is_finite() {
        retain_probability.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut rng = ChaCha8Rng::seed_from_u64(retention_seed);
    let mut interlink_affinity = BTreeMap::new();
    let mut rank_floor = BTreeMap::new();

    let mut skill_ids = parent.skill_ids.clone();
    skill_ids.sort();
    for sid in skill_ids {
        let u: f64 = rng.gen();
        if u >= retain_p {
            continue;
        }
        let rank = parent
            .skill_ranks
            .get(&sid)
            .copied()
            .unwrap_or(Rank::Basic);
        interlink_affinity.insert(sid.clone(), affinity_from_rank(rank));
        rank_floor.insert(sid, demote_rank(rank));
    }

    let mut tag_bias = BTreeMap::new();
    for tag in &parent.tags {
        tag_bias.insert(tag.clone(), 1.0);
    }

    Heritage {
        interlink_affinity,
        rank_floor,
        tag_bias,
        inherit_strength,
        provenance: HeritageProvenance {
            parent_seeds: vec![parent.seed],
            generations_simulated: 1,
            lineage_id: None,
        },
    }
}

/// Blend two parent heritages (affinities/floors/tags max-merged; strength averaged).
pub fn blend_heritage(a: &Heritage, b: &Heritage) -> Heritage {
    let mut interlink_affinity = a.interlink_affinity.clone();
    for (k, v) in &b.interlink_affinity {
        interlink_affinity
            .entry(k.clone())
            .and_modify(|e| *e = e.max(*v))
            .or_insert(*v);
    }
    let mut rank_floor = a.rank_floor.clone();
    for (k, v) in &b.rank_floor {
        rank_floor
            .entry(k.clone())
            .and_modify(|e| {
                if *v > *e {
                    *e = *v;
                }
            })
            .or_insert(*v);
    }
    let mut tag_bias = a.tag_bias.clone();
    for (k, v) in &b.tag_bias {
        tag_bias
            .entry(k.clone())
            .and_modify(|e| *e = e.max(*v))
            .or_insert(*v);
    }
    let mut parent_seeds = a.provenance.parent_seeds.clone();
    parent_seeds.extend(b.provenance.parent_seeds.iter().copied());
    parent_seeds.sort_unstable();
    parent_seeds.dedup();

    Heritage {
        interlink_affinity,
        rank_floor,
        tag_bias,
        inherit_strength: (a.inherit_strength + b.inherit_strength) * 0.5,
        provenance: HeritageProvenance {
            parent_seeds,
            generations_simulated: a
                .provenance
                .generations_simulated
                .max(b.provenance.generations_simulated)
                .saturating_add(1),
            lineage_id: a.provenance.lineage_id.clone().or(b.provenance.lineage_id.clone()),
        },
    }
}

/// Single-parent lineage: mint → derive heritage → mint next generation, `generations` times.
///
/// Returns the **final** profile and the heritage used for that last mint
/// (`Heritage::empty()` when `generations == 0` mint is root-only).
///
/// Seeds: generation `g` uses `root_seed.wrapping_add(g)`; retention uses
/// `root_seed.wrapping_add(10_000 + g)`.
pub fn simulate_lineage(
    pack: &ContentPack,
    era_id: &str,
    root_seed: u64,
    generations: u32,
    constraints: &MintConstraints,
    retain_probability: f64,
    inherit_strength: f64,
) -> Result<(Profile, Heritage), MintError> {
    let mut heritage = Heritage::empty();
    let mut profile = mint_with_heritage(pack, era_id, root_seed, constraints, None)?;

    if generations == 0 {
        return Ok((profile, heritage));
    }

    for g in 0..generations {
        let retention_seed = root_seed.wrapping_add(10_000 + u64::from(g));
        heritage = derive_heritage(&profile, retention_seed, retain_probability, inherit_strength);
        heritage.provenance.generations_simulated = g + 1;
        let child_seed = root_seed.wrapping_add(u64::from(g) + 1);
        profile = mint_with_heritage(pack, era_id, child_seed, constraints, Some(&heritage))?;
    }

    Ok((profile, heritage))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{workspace_data_dir, ContentPack};
    use crate::mint::mint;

    fn pack() -> ContentPack {
        ContentPack::load_dir(workspace_data_dir()).expect("load")
    }

    #[test]
    fn derive_is_deterministic() {
        let p = pack();
        let parent = mint(
            &p,
            "NEO",
            7,
            &MintConstraints {
                occupation_id: Some("job_shelter_builder".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let a = derive_heritage(&parent, 99, DEFAULT_RETAIN_PROBABILITY, 0.6);
        let b = derive_heritage(&parent, 99, DEFAULT_RETAIN_PROBABILITY, 0.6);
        assert_eq!(a, b);
        assert!(a.inherit_strength == 0.6);
    }

    #[test]
    fn heritage_can_change_mint_vs_orphan() {
        let p = pack();
        let c = MintConstraints {
            occupation_id: Some("job_shelter_builder".into()),
            ..Default::default()
        };
        let parent = mint(&p, "NEO", 3, &c).unwrap();
        let h = derive_heritage(&parent, 1, 1.0, 1.0); // keep all skills
        assert!(!h.interlink_affinity.is_empty());

        let orphan = mint_with_heritage(&p, "NEO", 100, &c, None).unwrap();
        let heir = mint_with_heritage(&p, "NEO", 100, &c, Some(&h)).unwrap();
        // Same seed + constraints; heritage may change extras and/or ranks.
        let same = orphan.skill_ids == heir.skill_ids && orphan.skill_ranks == heir.skill_ranks;
        // With full retention + strength 1, bias is strong — often differs.
        // Allow rare equality but prefer difference; if equal, floors still applied when skills match.
        if same {
            for (sid, floor) in &h.rank_floor {
                if let Some(r) = heir.skill_ranks.get(sid) {
                    assert!(*r >= *floor);
                }
            }
        } else {
            assert_ne!(orphan.skill_ranks, heir.skill_ranks);
        }
    }

    #[test]
    fn simulate_lineage_runs() {
        let p = pack();
        let c = MintConstraints::default();
        let (prof, h) = simulate_lineage(
            &p,
            "NEO",
            42,
            3,
            &c,
            DEFAULT_RETAIN_PROBABILITY,
            0.7,
        )
        .unwrap();
        assert!(!prof.occupation_id.is_empty());
        assert_eq!(h.provenance.generations_simulated, 3);
    }

    #[test]
    fn rank_floors_respected_when_skill_present() {
        let p = pack();
        let c = MintConstraints {
            occupation_id: Some("job_village_potter".into()),
            ..Default::default()
        };
        let mut h = Heritage::empty();
        h.inherit_strength = 1.0;
        h.rank_floor.insert(
            "skill_open_firing_pottery".into(),
            Rank::Advanced,
        );
        // Force many seeds until skill is on profile (core for potter includes it)
        let prof = mint_with_heritage(&p, "NEO", 1, &c, Some(&h)).unwrap();
        assert!(prof.skill_ids.iter().any(|s| s == "skill_open_firing_pottery"));
        assert_eq!(
            prof.skill_ranks.get("skill_open_firing_pottery"),
            Some(&Rank::Advanced)
        );
    }
}

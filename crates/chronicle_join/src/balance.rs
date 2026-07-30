//! Economy / governance **ratio balance** against biome resource availability.
//!
//! Goals:
//! - Resource yields scale with `baseline_abundance` × biome match × richness.  
//! - Transition floors, suggested levies, and tribute scale the same way (poor
//!   biomes are not held to rich-plain targets).  
//! - Hosts pass a single `richness` (≥ 0) for area/magic/tech surplus; kit stays
//!   pure and deterministic.
//!
//! Not a full market sim — soft floors and host suggestions only.

use crate::ecosystem::AnimalDensities;
use crate::governance::CommunityTreasury;
use crate::resources::{ResourceDef, ResourcePack, Stockpile};
use era_skills::{ContentPack, EraTransition};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Default fraction of private stocks suggested as a light levy (before biome scale).
pub const DEFAULT_LEVY_FRACTION: f64 = 0.12;

/// Biome match in \[0, 1\] for a resource definition vs place biomes.
///
/// - Empty place biomes → treat as `general` (0.5 if resource has tags, else 1.0).  
/// - Resource with no `biome_tags` or containing `general` → 1.0 when any biome present.  
/// - Else 1.0 if any tag overlaps, else 0.15 (still some trade trickle).
pub fn biome_match_score(resource: &ResourceDef, place_biomes: &[String]) -> f64 {
    let tags = &resource.biome_tags;
    if place_biomes.is_empty() {
        return if tags.is_empty() || tags.iter().any(|t| t == "general") {
            0.75
        } else {
            0.4
        };
    }
    if tags.is_empty() || tags.iter().any(|t| t == "general") {
        return 1.0;
    }
    let hit = tags
        .iter()
        .any(|t| place_biomes.iter().any(|b| b == t));
    if hit {
        1.0
    } else {
        0.15
    }
}

/// Effective relative abundance at a place.
///
/// `richness` multiplies global surplus (area, tech, host event). Clamped ≥ 0.
pub fn effective_abundance(
    resource: &ResourceDef,
    place_biomes: &[String],
    richness: f64,
) -> f64 {
    let r = if richness.is_finite() && richness >= 0.0 {
        richness
    } else {
        1.0
    };
    let base = if resource.baseline_abundance.is_finite() {
        resource.baseline_abundance.max(0.0)
    } else {
        1.0
    };
    base * biome_match_score(resource, place_biomes) * r
}

/// Aggregate “how rich is this place” from average effective abundance of listed ids
/// (or all pack resources if `ids` empty).
pub fn place_richness_index(
    resources: &ResourcePack,
    place_biomes: &[String],
    ids: &[&str],
    richness: f64,
) -> f64 {
    let mut sum = 0.0;
    let mut n = 0u32;
    if ids.is_empty() {
        for def in resources.iter() {
            sum += effective_abundance(def, place_biomes, richness);
            n += 1;
        }
    } else {
        for id in ids {
            if let Some(def) = resources.get(id) {
                sum += effective_abundance(def, place_biomes, richness);
                n += 1;
            }
        }
    }
    if n == 0 {
        1.0
    } else {
        (sum / f64::from(n)).max(0.05)
    }
}

/// Seed a stockpile from biome availability (host worldgen / sandbox fill).
///
/// `pop_scale` ≈ household count; each unit of effective abundance →
/// `units_per_abundance` stock (default 4).
pub fn seed_stocks_for_biomes(
    resources: &ResourcePack,
    place_biomes: &[String],
    richness: f64,
    pop_scale: f64,
    units_per_abundance: f64,
) -> Stockpile {
    let pop = if pop_scale.is_finite() && pop_scale > 0.0 {
        pop_scale
    } else {
        1.0
    };
    let upa = if units_per_abundance.is_finite() && units_per_abundance > 0.0 {
        units_per_abundance
    } else {
        4.0
    };
    let mut stocks = Stockpile::new();
    for def in resources.iter() {
        let eff = effective_abundance(def, place_biomes, richness);
        let qty = (eff * pop * upa).floor().max(0.0) as u64;
        if qty > 0 {
            stocks.add(&def.id, qty);
        }
    }
    stocks
}

/// Scale era transition `min_resources` by place richness index.
///
/// Base floors assume richness ≈ 1.0 (reference plain). Poor biomes lower floors;
/// rich biomes raise them (capped) so surplus regions still need real stock.
pub fn scale_transition_resource_floors(
    base: &BTreeMap<String, u64>,
    resources: &ResourcePack,
    place_biomes: &[String],
    richness: f64,
) -> BTreeMap<String, u64> {
    let mut out = BTreeMap::new();
    for (id, need) in base {
        let factor = if let Some(def) = resources.get(id) {
            // Per-resource availability relative to baseline-only (no biome) at richness 1
            let at_place = effective_abundance(def, place_biomes, richness);
            let ref_ab = def.baseline_abundance.max(0.05);
            (at_place / ref_ab).clamp(0.35, 2.5)
        } else {
            richness.clamp(0.35, 2.5)
        };
        let scaled = ((*need as f64) * factor).ceil().max(1.0) as u64;
        out.insert(id.clone(), scaled);
    }
    out
}

/// Transition readiness using **biome-scaled** resource floors when a pack is provided.
pub fn era_transition_readiness_scaled(
    pack: &ContentPack,
    from_era: &str,
    population: &[&era_skills::Profile],
    context: &crate::context::ContextState,
    stocks: Option<&Stockpile>,
    resources: &ResourcePack,
    place_biomes: &[String],
    richness: f64,
) -> crate::labor::EconomyReport {
    use crate::labor::{EconomyGap, EconomyReport};
    use era_skills::EraEconomy;

    let mut gaps = Vec::new();
    let Some(era) = pack.get_era(from_era) else {
        return EconomyReport::from_gaps(vec![EconomyGap::MissingTech {
            tech: format!("unknown_era:{from_era}"),
        }]);
    };
    let Some(EraEconomy {
        transition: Some(tr),
        ..
    }) = era.economy.as_ref()
    else {
        return EconomyReport::from_gaps(vec![]);
    };

    // Reuse population / jobs / tech via public era_transition then replace resource gaps
    // — cleaner to inline checks with scaled floors.
    if (population.len() as u32) < tr.min_population {
        gaps.push(EconomyGap::Underpopulated {
            have: population.len(),
            need: tr.min_population,
        });
    }
    for t in &tr.required_occupations {
        let have = crate::labor::count_matching(population, t);
        if have < t.min_count {
            let target = match (&t.occupation_id, &t.tag) {
                (Some(j), Some(tag)) => format!("{j}+tag:{tag}"),
                (Some(j), None) => j.clone(),
                (None, Some(tag)) => format!("tag:{tag}"),
                (None, None) => "(empty)".into(),
            };
            gaps.push(EconomyGap::UnderfilledRole {
                target,
                have,
                need: t.min_count,
            });
        }
    }
    for tech in &tr.required_context_tech {
        if !context.has_tech(tech) {
            gaps.push(EconomyGap::MissingTech {
                tech: tech.clone(),
            });
        }
    }
    let floors = scale_transition_resource_floors(&tr.min_resources, resources, place_biomes, richness);
    if let Some(stocks) = stocks {
        for (id, need) in &floors {
            let have = stocks.get(id);
            if have < *need {
                gaps.push(EconomyGap::MissingResource {
                    id: id.clone(),
                    have,
                    need: *need,
                });
            }
        }
    } else if !floors.is_empty() {
        for (id, need) in &floors {
            gaps.push(EconomyGap::MissingResource {
                id: id.clone(),
                have: 0,
                need: *need,
            });
        }
    }
    let _ = tr as &EraTransition;
    EconomyReport::from_gaps(gaps)
}

/// Suggested levy amounts from private stocks (fraction × biome-aware cap).
///
/// Never suggests more than `have`; scales fraction up slightly in rich biomes
/// and down in poor ones for each resource.
pub fn suggested_levy_from_private(
    private: &Stockpile,
    resources: &ResourcePack,
    place_biomes: &[String],
    richness: f64,
    base_fraction: f64,
) -> BTreeMap<String, u64> {
    let frac = if base_fraction.is_finite() && base_fraction > 0.0 {
        base_fraction.clamp(0.01, 0.5)
    } else {
        DEFAULT_LEVY_FRACTION
    };
    let mut out = BTreeMap::new();
    for (id, &have) in &private.amounts {
        if have == 0 {
            continue;
        }
        let scale = if let Some(def) = resources.get(id) {
            let eff = effective_abundance(def, place_biomes, richness);
            let ref_ab = def.baseline_abundance.max(0.05);
            (eff / ref_ab).clamp(0.4, 1.75)
        } else {
            1.0
        };
        let n = ((have as f64) * frac * scale).floor() as u64;
        if n > 0 {
            out.insert(id.clone(), n.min(have));
        }
    }
    out
}

/// Suggested tribute from subject treasury → overlord (fraction of treasury stocks).
pub fn suggested_tribute(
    from: &CommunityTreasury,
    resources: &ResourcePack,
    from_biomes: &[String],
    richness: f64,
    fraction: f64,
) -> BTreeMap<String, u64> {
    suggested_levy_from_private(&from.stocks, resources, from_biomes, richness, fraction)
}

/// Soft animal harvest pressure vs baseline abundance of meat/hide chain.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BiomeEconomyAudit {
    /// Place biomes.
    pub biomes: Vec<String>,
    /// Host richness multiplier used.
    pub richness: f64,
    /// Mean effective abundance over pack.
    pub mean_abundance: f64,
    /// Per-resource effective abundance.
    pub resources: BTreeMap<String, f64>,
    /// Transition floors (scaled) if era provided.
    pub scaled_transition_floors: BTreeMap<String, u64>,
    /// Notes for authors.
    pub notes: Vec<String>,
}

/// Full audit for sandbox / content authors.
pub fn audit_biome_economy(
    resources: &ResourcePack,
    place_biomes: &[String],
    richness: f64,
    pack: Option<&ContentPack>,
    era_id: Option<&str>,
    animal_dens: Option<&AnimalDensities>,
) -> BiomeEconomyAudit {
    let mut map = BTreeMap::new();
    let mut sum = 0.0;
    let mut n = 0u32;
    for def in resources.iter() {
        let e = effective_abundance(def, place_biomes, richness);
        map.insert(def.id.clone(), e);
        sum += e;
        n += 1;
    }
    let mean = if n == 0 { 1.0 } else { sum / f64::from(n) };

    let mut floors = BTreeMap::new();
    let mut notes = Vec::new();
    if let (Some(pack), Some(era)) = (pack, era_id) {
        if let Some(era_rec) = pack.get_era(era) {
            if let Some(eco) = &era_rec.economy {
                if let Some(tr) = &eco.transition {
                    floors = scale_transition_resource_floors(
                        &tr.min_resources,
                        resources,
                        place_biomes,
                        richness,
                    );
                    notes.push(format!(
                        "transition floors scaled for era {era} (richness={richness:.2})"
                    ));
                }
            }
        }
    }

    // Animal vs meat abundance sanity
    if let Some(dens) = animal_dens {
        let prey: f64 = dens.values().sum();
        let meat = map.get("res_raw_meat").copied().unwrap_or(0.0)
            + map.get("res_carcass_small").copied().unwrap_or(0.0)
            + map.get("res_carcass_large").copied().unwrap_or(0.0);
        if prey > 0.01 && meat > 0.01 {
            let ratio = meat / prey.max(0.01);
            notes.push(format!(
                "animal dens_sum={prey:.2} vs meat-chain abundance={meat:.2} (ratio={ratio:.2}; ~0.35–4 healthy)"
            ));
            if ratio < 0.2 {
                notes.push("WARN: meat-chain abundance low vs wildlife dens — raise animal yields or meat baseline".into());
            }
            if ratio > 5.0 {
                notes.push("WARN: meat-chain very high vs dens — may oversupply food economy".into());
            }
        }
    }

    // Ore scarcity in non-mountain
    if place_biomes.iter().all(|b| b != "mountain") {
        if let Some(tin) = map.get("res_tin_ore") {
            if *tin > 0.2 {
                notes.push(format!(
                    "tin effective={tin:.2} off-mountain (trade trickle OK if ~0.15× baseline)"
                ));
            }
        }
    }

    notes.push(format!(
        "mean_abundance={mean:.3}; seed tip: pop_scale×4×abundance ≈ starting stocks"
    ));

    BiomeEconomyAudit {
        biomes: place_biomes.to_vec(),
        richness,
        mean_abundance: mean,
        resources: map,
        scaled_transition_floors: floors,
        notes,
    }
}

/// Floor on the **raw** place signal before intensity blend (not the final mint weight).
pub const OCCUPATION_INFLUENCE_FLOOR: f64 = 0.05;

/// Default influence intensity for **BRZ and later** when no leadership amplifier applies.
///
/// Final weight: `1.0 + (raw_signal − 1.0) × intensity` (see [`apply_influence_intensity`]).
/// **NEO** does not use place→occupation weighting (see [`influence_intensity_for_era`]).
pub const INFLUENCE_INTENSITY_BASE: f64 = 0.3;

/// Leadership amplifier (BRZ).
pub const INFLUENCE_INTENSITY_LEADERSHIP_BRZ: f64 = 0.5;

/// Leadership amplifier (IRN).
pub const INFLUENCE_INTENSITY_LEADERSHIP_IRN: f64 = 0.7;

/// Leadership amplifier for **CLA** (Classical) and later reference eras.
pub const INFLUENCE_INTENSITY_LEADERSHIP_CLA_PLUS: f64 = 0.85;

/// Reference average effective abundance for the raw place signal.
const INFLUENCE_ABUNDANCE_REF: f64 = 0.7;

/// Intensity used when minting under occupation influence.
///
/// - **NEO:** always **0** — Neolithic communities have more people than differentiated
///   occupations; place affinity does not steer background job mix (uniform / heritage only).
/// - **BRZ+:** mild base intensity **0.3** without leadership; leadership **amplifies**
///   by era (coordination / public attention), not a hard gate and not perfect foresight.
///
/// Suggested post-IRN era code: **`CLA`** (Classical). Unknown era ids use CLA+ intensity
/// when leadership is occupied so future packs do not fall back to base by accident.
pub fn influence_intensity_for_era(era_id: &str, leadership_occupied: bool) -> f64 {
    // Neolithic: no occupational place-weighting (undifferentiated labor vs headcount).
    if era_id == "NEO" {
        return 0.0;
    }
    if !leadership_occupied {
        return INFLUENCE_INTENSITY_BASE;
    }
    match era_id {
        "BRZ" => INFLUENCE_INTENSITY_LEADERSHIP_BRZ,
        "IRN" => INFLUENCE_INTENSITY_LEADERSHIP_IRN,
        // CLA (Classical) and any later / host era codes
        _ => INFLUENCE_INTENSITY_LEADERSHIP_CLA_PLUS,
    }
}

/// Blend a raw place signal toward neutral using intensity in \[0, 1\].
///
/// `intensity = 0` → all weights 1.0 (uniform).  
/// `intensity = 1` → full raw signal (strong steer; not the default product intent).
pub fn apply_influence_intensity(raw_signal: f64, intensity: f64) -> f64 {
    let t = if intensity.is_finite() {
        intensity.clamp(0.0, 1.0)
    } else {
        INFLUENCE_INTENSITY_BASE
    };
    let raw = if raw_signal.is_finite() && raw_signal > 0.0 {
        raw_signal
    } else {
        1.0
    };
    let w = 1.0 + (raw - 1.0) * t;
    if w.is_finite() && w > 0.0 {
        w
    } else {
        OCCUPATION_INFLUENCE_FLOOR
    }
}

/// Raw place signal from affinities + abundance (before intensity blend).
///
/// Empty affinity → 1.0. Otherwise:
/// `max(FLOOR, (avg_eff / REF)² × (1 + emphasis))` with
/// `avg_eff = Σ (aff × effective_abundance) / Σ aff`.
pub fn occupation_place_signal(
    occupation: &era_skills::OccupationRecord,
    resources: &ResourcePack,
    place_biomes: &[String],
    richness: f64,
) -> f64 {
    let aff = &occupation.resource_affinity;
    if aff.is_empty() {
        return 1.0;
    }
    let mut score = 0.0;
    let mut total_aff = 0.0;
    for (rid, a) in aff {
        if !a.is_finite() || *a <= 0.0 {
            continue;
        }
        total_aff += *a;
        let eff = resources
            .get(rid)
            .map(|def| effective_abundance(def, place_biomes, richness))
            .unwrap_or(0.0);
        score += *a * eff;
    }
    if total_aff <= 0.0 {
        return 1.0;
    }
    let avg_eff = score / total_aff;
    let emphasis = total_aff.min(4.0);
    let rel = (avg_eff / INFLUENCE_ABUNDANCE_REF).max(0.0);
    let raw = rel * rel * (1.0 + emphasis);
    if raw.is_finite() {
        raw.max(OCCUPATION_INFLUENCE_FLOOR)
    } else {
        OCCUPATION_INFLUENCE_FLOOR
    }
}

/// Pure occupation influence weights from local resource character × intensity.
///
/// **Always applies** a mild prior at [`INFLUENCE_INTENSITY_BASE`] when callers pass that
/// intensity. Leadership does not enable/disable the layer — it only raises intensity
/// via [`influence_intensity_for_era`].
///
/// Unknown affinity keys contribute 0 abundance. Weights are always finite and &gt; 0.
pub fn occupation_influence_weights<'a, I>(
    occupations: I,
    resources: &ResourcePack,
    place_biomes: &[String],
    richness: f64,
    intensity: f64,
) -> BTreeMap<String, f64>
where
    I: IntoIterator<Item = &'a era_skills::OccupationRecord>,
{
    let mut out = BTreeMap::new();
    for occ in occupations {
        let w = occupation_place_weight(occ, resources, place_biomes, richness, intensity);
        out.insert(occ.id.clone(), w);
    }
    out
}

/// Single-occupation mint weight = intensity blend of [`occupation_place_signal`].
pub fn occupation_place_weight(
    occupation: &era_skills::OccupationRecord,
    resources: &ResourcePack,
    place_biomes: &[String],
    richness: f64,
    intensity: f64,
) -> f64 {
    let raw = occupation_place_signal(occupation, resources, place_biomes, richness);
    apply_influence_intensity(raw, intensity)
}

/// Background mint with place influence at an explicit intensity.
///
/// Pass [`INFLUENCE_INTENSITY_BASE`] for the default mild skew, or
/// [`influence_intensity_for_era`] when the host knows whether leadership is occupied.
pub fn mint_background_with_influence(
    pack: &ContentPack,
    resources: &ResourcePack,
    era_id: &str,
    seed: u64,
    constraints: &era_skills::MintConstraints,
    place_biomes: &[String],
    richness: f64,
    intensity: f64,
) -> Result<era_skills::Profile, era_skills::MintError> {
    let occupations: Vec<&era_skills::OccupationRecord> = pack
        .occupation_ids_for_era(era_id)
        .filter_map(|id| pack.get_occupation(id))
        .collect();
    let weights =
        occupation_influence_weights(occupations, resources, place_biomes, richness, intensity);
    era_skills::mint_background_weighted(
        pack,
        era_id,
        seed,
        constraints,
        Some(&weights),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::workspace_data_dir;

    fn pack_res() -> ResourcePack {
        ResourcePack::load_dir(workspace_data_dir().join("resources")).unwrap()
    }

    #[test]
    fn woodland_has_more_timber_than_arid() {
        let res = pack_res();
        let timber = res.get("res_timber").unwrap();
        let wood = effective_abundance(timber, &["woodland".into()], 1.0);
        let arid = effective_abundance(timber, &["arid_plain".into()], 1.0);
        assert!(wood > arid, "wood={wood} arid={arid}");
    }

    #[test]
    fn richness_scales_stocks() {
        let res = pack_res();
        let biomes = vec!["grassy_plain".into()];
        let a = seed_stocks_for_biomes(&res, &biomes, 1.0, 2.0, 4.0);
        let b = seed_stocks_for_biomes(&res, &biomes, 2.0, 2.0, 4.0);
        assert!(b.get("res_grain") >= a.get("res_grain"));
    }

    #[test]
    fn transition_floors_scale_with_poor_biome() {
        let res = pack_res();
        let mut base = BTreeMap::new();
        base.insert("res_grain".into(), 10u64);
        let rich = scale_transition_resource_floors(
            &base,
            &res,
            &["grassy_plain".into()],
            1.0,
        );
        let poor = scale_transition_resource_floors(
            &base,
            &res,
            &["mountain".into()],
            0.5,
        );
        // mountain grain match low → floor not higher than rich plain
        assert!(poor.get("res_grain").copied().unwrap_or(0) <= rich.get("res_grain").copied().unwrap_or(0) + 2);
    }

    #[test]
    fn influence_neutral_affinity_is_one() {
        let res = pack_res();
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let elder = pack.get_occupation("job_camp_elder").unwrap();
        assert!(elder.resource_affinity.is_empty());
        let w = occupation_place_weight(
            elder,
            &res,
            &["mountain".into()],
            1.0,
            INFLUENCE_INTENSITY_BASE,
        );
        assert!((w - 1.0).abs() < 1e-9, "neutral w={w}");
    }

    #[test]
    fn influence_intensity_curve_by_era() {
        // NEO: never place-weights occupations (more people than differentiated jobs).
        assert!((influence_intensity_for_era("NEO", false) - 0.0).abs() < 1e-12);
        assert!((influence_intensity_for_era("NEO", true) - 0.0).abs() < 1e-12);
        assert!((influence_intensity_for_era("BRZ", false) - 0.3).abs() < 1e-12);
        assert!((influence_intensity_for_era("BRZ", true) - 0.5).abs() < 1e-12);
        assert!((influence_intensity_for_era("IRN", true) - 0.7).abs() < 1e-12);
        assert!((influence_intensity_for_era("CLA", true) - 0.85).abs() < 1e-12);
        assert!((influence_intensity_for_era("MED", true) - 0.85).abs() < 1e-12);
    }

    #[test]
    fn neo_influence_weights_are_uniform_neutral() {
        let res = pack_res();
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let occs: Vec<_> = pack
            .occupation_ids_for_era("NEO")
            .filter_map(|id| pack.get_occupation(id))
            .collect();
        let intensity = influence_intensity_for_era("NEO", true);
        let map = occupation_influence_weights(
            occs.iter().copied(),
            &res,
            &["river_valley".into()],
            1.0,
            intensity,
        );
        assert!(map.values().all(|w| (*w - 1.0).abs() < 1e-9));
    }

    #[test]
    fn influence_base_is_mild_not_dominant() {
        let res = pack_res();
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let miner = pack.get_occupation("job_ore_miner").unwrap();
        let raw = occupation_place_signal(miner, &res, &["mountain".into()], 1.0);
        let mild = apply_influence_intensity(raw, INFLUENCE_INTENSITY_BASE);
        let lead = apply_influence_intensity(raw, INFLUENCE_INTENSITY_LEADERSHIP_BRZ);
        // Mild: above neutral, well below full raw signal.
        assert!(mild > 1.0 && mild < raw, "mild={mild} raw={raw}");
        assert!(lead > mild && lead < raw, "lead={lead} mild={mild} raw={raw}");
        // Default product intent: specialist not 2× neutral at base intensity.
        assert!(mild < 2.0, "base intensity should stay slight, mild={mild}");
    }

    #[test]
    fn influence_miner_skews_mountain_over_plain() {
        let res = pack_res();
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let miner = pack.get_occupation("job_ore_miner").unwrap();
        assert!(!miner.resource_affinity.is_empty());
        let mountain = occupation_place_weight(
            miner,
            &res,
            &["mountain".into()],
            1.0,
            INFLUENCE_INTENSITY_BASE,
        );
        let plain = occupation_place_weight(
            miner,
            &res,
            &["grassy_plain".into()],
            1.0,
            INFLUENCE_INTENSITY_BASE,
        );
        assert!(mountain > plain, "mountain={mountain} plain={plain}");
        assert!(mountain > 1.0, "on-biome specialist should beat neutral");
        // Off-biome still common (imperfect attention), not near-zero.
        assert!(plain > 0.5, "off-biome should remain viable plain={plain}");
    }

    #[test]
    fn influence_fisher_skews_river() {
        let res = pack_res();
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let fisher = pack.get_occupation("job_shore_fisher").unwrap();
        let river = occupation_place_weight(
            fisher,
            &res,
            &["river_valley".into()],
            1.0,
            INFLUENCE_INTENSITY_BASE,
        );
        let arid = occupation_place_weight(
            fisher,
            &res,
            &["arid_plain".into()],
            1.0,
            INFLUENCE_INTENSITY_BASE,
        );
        assert!(river > arid, "river={river} arid={arid}");
    }

    #[test]
    fn influence_map_covers_era_jobs() {
        let res = pack_res();
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let occs: Vec<_> = pack
            .occupation_ids_for_era("NEO")
            .filter_map(|id| pack.get_occupation(id))
            .collect();
        let map = occupation_influence_weights(
            occs.iter().copied(),
            &res,
            &["woodland".into()],
            1.0,
            INFLUENCE_INTENSITY_BASE,
        );
        assert_eq!(map.len(), occs.len());
        assert!(map.values().all(|w| w.is_finite() && *w > 0.0));
        let timber = map.get("job_timber_feller").copied().unwrap_or(0.0);
        let fisher = map.get("job_shore_fisher").copied().unwrap_or(0.0);
        assert!(timber > fisher, "timber={timber} fisher={fisher}");
    }

    #[test]
    fn mint_with_influence_is_deterministic() {
        let res = pack_res();
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let c = era_skills::MintConstraints::default();
        let biomes = vec!["mountain".into()];
        let a = mint_background_with_influence(
            &pack,
            &res,
            "BRZ",
            99,
            &c,
            &biomes,
            1.0,
            INFLUENCE_INTENSITY_BASE,
        )
        .unwrap();
        let b = mint_background_with_influence(
            &pack,
            &res,
            "BRZ",
            99,
            &c,
            &biomes,
            1.0,
            INFLUENCE_INTENSITY_BASE,
        )
        .unwrap();
        assert_eq!(a.occupation_id, b.occupation_id);
        assert_eq!(a.skill_ids, b.skill_ids);
    }

    #[test]
    fn influence_single_forced_occupation_is_stable() {
        let res = pack_res();
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let c = era_skills::MintConstraints {
            occupation_id: Some("job_ore_miner".into()),
            ..Default::default()
        };
        let biomes = vec!["grassy_plain".into()];
        // Even off-biome, forced occupation still mints (weights never gate eligibility).
        let p = mint_background_with_influence(
            &pack,
            &res,
            "BRZ",
            3,
            &c,
            &biomes,
            1.0,
            INFLUENCE_INTENSITY_BASE,
        )
        .unwrap();
        assert_eq!(p.occupation_id, "job_ore_miner");
    }

    #[test]
    fn influence_off_biome_does_not_zero_specialist() {
        let res = pack_res();
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let miner = pack.get_occupation("job_ore_miner").unwrap();
        let w = occupation_place_weight(
            miner,
            &res,
            &["grassy_plain".into()],
            1.0,
            INFLUENCE_INTENSITY_BASE,
        );
        assert!(w > 0.5, "w={w}");
        let on = occupation_place_weight(
            miner,
            &res,
            &["mountain".into()],
            1.0,
            INFLUENCE_INTENSITY_BASE,
        );
        assert!(on > w);
    }

    #[test]
    fn influence_sample_mountain_beats_plain_extractive() {
        let res = pack_res();
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let occs: Vec<_> = pack
            .occupation_ids_for_era("BRZ")
            .filter_map(|id| pack.get_occupation(id))
            .collect();
        let mountain_w = occupation_influence_weights(
            occs.iter().copied(),
            &res,
            &["mountain".into()],
            1.0,
            INFLUENCE_INTENSITY_BASE,
        );
        let plain_w = occupation_influence_weights(
            occs.iter().copied(),
            &res,
            &["grassy_plain".into()],
            1.0,
            INFLUENCE_INTENSITY_BASE,
        );
        let c = era_skills::MintConstraints::default();
        let is_extractive = |id: &str| {
            matches!(
                id,
                "job_ore_miner"
                    | "job_tin_prospector"
                    | "job_copper_furnace_hand"
                    | "job_bronze_smith"
                    | "job_bronze_tool_finisher"
                    | "job_bronze_armorer"
            )
        };
        let count = |weights: &BTreeMap<String, f64>, base: u64| {
            let mut n = 0usize;
            for i in 0..100u64 {
                let p = era_skills::mint_background_weighted(
                    &pack,
                    "BRZ",
                    base + i,
                    &c,
                    Some(weights),
                )
                .unwrap();
                if is_extractive(&p.occupation_id) {
                    n += 1;
                }
            }
            n
        };
        let m = count(&mountain_w, 20_000);
        let p = count(&plain_w, 30_000);
        // Slight skew: mountain should mint more extractive jobs than plain, not dominate.
        assert!(m > p, "mountain extractive={m} plain={p}");
        assert!(m < 55, "should not strongly steer (mountain extractive={m}/100)");
    }

    #[test]
    fn levy_never_exceeds_private() {
        let res = pack_res();
        let mut private = Stockpile::new();
        private.add("res_grain", 7);
        let levy = suggested_levy_from_private(
            &private,
            &res,
            &["grassy_plain".into()],
            1.0,
            0.5,
        );
        assert!(levy.get("res_grain").copied().unwrap_or(0) <= 7);
    }
}

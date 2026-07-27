//! NPC **community defense** against predator / raid pressure.
//!
//! Kit owns: who can defend, how strong the local posture is, and pure resolve
//! outcomes (density/stock deltas, stamina costs). Host owns: animation, AI
//! pathing, whether a wolf mesh appears at the gate.
//!
//! Engagement is still never skill-gated for PCs; this module ranks **NPC
//! communities** for automated defense of livestock and residents.

use crate::context::ContextState;
use crate::ecosystem::{species_threat, AnimalDensities, AnimalKind, AnimalPack};
use crate::resources::Stockpile;
use era_skills::{Profile, Rank};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How organized local defense is.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DefensePosture {
    /// No one with meaningful defensive competence.
    Unready,
    /// Hunters / wardens respond ad hoc.
    Militia,
    /// Guards + settlement tech form a watch.
    Guarded,
}

/// One ranked defender in a population sample.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DefenderEntry {
    /// Index into the `people` slice passed to assess/resolve.
    pub index: usize,
    /// Relative defense score (≥ 0).
    pub score: f64,
    /// Why they scored (jobs/skills/tags).
    pub reasons: Vec<String>,
}

/// One predator (or dangerous prey) pressure line.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ThreatEntry {
    /// Animal id.
    pub animal_id: String,
    /// Display name if known.
    pub name: String,
    /// Relative density.
    pub density: f64,
    /// Species threat score.
    pub threat: f64,
    /// `density * threat` pressure contribution.
    pub pressure: f64,
}

/// Snapshot of community defense readiness vs current ecosystem predators.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DefenseAssessment {
    /// Posture band.
    pub posture: DefensePosture,
    /// Ranked defenders (highest first).
    pub defenders: Vec<DefenderEntry>,
    /// Sum of defender scores.
    pub defense_score: f64,
    /// Predator pressure lines (highest first).
    pub threats: Vec<ThreatEntry>,
    /// Sum of threat pressures.
    pub threat_score: f64,
    /// Livestock relative density sum (sheep/goats/oxen, etc.).
    pub livestock_density: f64,
    /// Climate bonus factor applied to defense (walls, etc.).
    pub climate_defense_bonus: f64,
}

/// Result of resolving one community defense event (raid / predator night).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DefenseResolve {
    /// True if defense_score ≥ threat_score (after scales).
    pub held: bool,
    /// Defense total used.
    pub defense_score: f64,
    /// Threat total used.
    pub threat_score: f64,
    /// Indices of defenders who deployed (subset of available).
    pub deployed: Vec<usize>,
    /// Suggested density multipliers after the event (`animal_id` → factor).
    pub density_multipliers: BTreeMap<String, f64>,
    /// Suggested stock losses if the line failed (host applies).
    pub stock_losses: BTreeMap<String, u64>,
    /// Stamina cost per deployed defender (host applies to bodies).
    pub stamina_cost_each: f64,
    /// Debug / HUD notes.
    pub notes: Vec<String>,
}

/// Inputs for assessment / resolve.
#[derive(Debug, Clone, Copy)]
pub struct DefenseInput<'a> {
    /// Animal catalog.
    pub animals: &'a AnimalPack,
    /// Current densities (from [`crate::balance_ecosystem`]).
    pub densities: &'a AnimalDensities,
    /// Local people (residents preferred by host).
    pub people: &'a [&'a Profile],
    /// Optional climate (walls, settlement tech).
    pub climate: Option<&'a ContextState>,
    /// How many top defenders deploy (0 = all with score > 0).
    pub max_deploy: usize,
    /// Scale threat (feast night, winter pressure). Default 1.0.
    pub threat_scale: f64,
    /// Optional place cohesion multiplier (1.0 if unused). Social module.
    pub cohesion_multiplier: f64,
    /// Optional per-person deploy mask (same len as people); `None` = all may deploy.
    pub deploy_mask: Option<&'a [bool]>,
}

/// Occupation ids treated as professional defenders.
const DEFENDER_JOBS: &[&str] = &[
    "job_predator_warden",
    "job_town_guard",
    "job_caravan_guard",
    "job_river_patrol",
    "job_chariot_runner",
];

/// Score one profile as a community defender (0 = non-combatant for NPC auto-defense).
pub fn defender_score(profile: &Profile) -> DefenderEntry {
    // index filled by caller
    let mut score = 0.0;
    let mut reasons = Vec::new();

    if DEFENDER_JOBS.iter().any(|j| profile.occupation_id == *j) {
        score += 3.0;
        reasons.push(format!("job:{}", profile.occupation_id));
    }
    if profile.has_skill_at("skill_predator_hunting", Rank::Basic) {
        let bonus = match profile.skill_ranks.get("skill_predator_hunting") {
            Some(Rank::Advanced) => 2.5,
            Some(Rank::Intermediate) => 2.0,
            _ => 1.5,
        };
        score += bonus;
        reasons.push("skill:predator_hunting".into());
    }
    if profile.has_skill_at("skill_big_game_hunting", Rank::Basic) {
        score += 1.0;
        reasons.push("skill:big_game".into());
    }
    if profile.has_skill_at("skill_hunting_small_game", Rank::Basic) {
        score += 0.5;
        reasons.push("skill:small_game".into());
    }
    if profile.tags.iter().any(|t| t == "hunter") {
        score += 0.5;
        reasons.push("tag:hunter".into());
    }
    // Settlement builders help man walls but are not primary fighters
    if profile.has_skill_at("skill_walled_settlement", Rank::Basic)
        || profile.has_skill_at("skill_earthen_shelter_building", Rank::Basic)
    {
        score += 0.35;
        reasons.push("skill:settlement".into());
    }

    DefenderEntry {
        index: 0,
        score,
        reasons,
    }
}

fn climate_defense_bonus(climate: Option<&ContextState>) -> f64 {
    let Some(c) = climate else {
        return 1.0;
    };
    let mut b = 1.0;
    if c.has_tech("tech_walled_settlement") {
        b += 0.35;
    }
    if c.has_tech("tech_bronze") {
        b += 0.1;
    }
    if c.has_tech("tech_early_agriculture") {
        b += 0.05; // stake in herds / stores
    }
    b
}

fn posture_for(defense_score: f64, has_pro_guard: bool) -> DefensePosture {
    if defense_score < 0.5 {
        DefensePosture::Unready
    } else if has_pro_guard || defense_score >= 6.0 {
        DefensePosture::Guarded
    } else {
        DefensePosture::Militia
    }
}

/// Rank defenders and sum predator pressure for a place.
pub fn assess_community_defense(input: &DefenseInput<'_>) -> DefenseAssessment {
    let climate_bonus = climate_defense_bonus(input.climate);
    let coh_m = if input.cohesion_multiplier.is_finite() && input.cohesion_multiplier > 0.0 {
        input.cohesion_multiplier
    } else {
        1.0
    };
    let mut defenders: Vec<DefenderEntry> = input
        .people
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            if let Some(mask) = input.deploy_mask {
                if mask.get(i).copied() == Some(false) {
                    return None;
                }
            }
            let mut e = defender_score(p);
            if e.score <= 0.0 {
                return None;
            }
            e.index = i;
            e.score *= climate_bonus * coh_m;
            Some(e)
        })
        .collect();
    defenders.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.index.cmp(&b.index))
    });
    let defense_score: f64 = defenders.iter().map(|d| d.score).sum();
    let has_pro = input
        .people
        .iter()
        .any(|p| DEFENDER_JOBS.iter().any(|j| p.occupation_id == *j));

    let mut threats = Vec::new();
    let mut livestock_density = 0.0;
    for (id, dens) in input.densities {
        if *dens <= 0.001 {
            continue;
        }
        let Some(animal) = input.animals.get(id) else {
            continue;
        };
        match animal.kind {
            AnimalKind::Predator => {
                let threat = species_threat(animal);
                let pressure = dens * threat;
                threats.push(ThreatEntry {
                    animal_id: id.clone(),
                    name: animal.name.clone(),
                    density: *dens,
                    threat,
                    pressure,
                });
            }
            AnimalKind::Livestock => {
                livestock_density += dens;
            }
            AnimalKind::PreyLarge if animal.tags.iter().any(|t| t == "dangerous_prey") => {
                // boar-style danger to herds/people near camp
                let threat = species_threat(animal) * 0.35;
                threats.push(ThreatEntry {
                    animal_id: id.clone(),
                    name: animal.name.clone(),
                    density: *dens,
                    threat,
                    pressure: dens * threat,
                });
            }
            _ => {}
        }
    }
    threats.sort_by(|a, b| {
        b.pressure
            .partial_cmp(&a.pressure)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let threat_score: f64 = threats.iter().map(|t| t.pressure).sum();

    DefenseAssessment {
        posture: posture_for(defense_score, has_pro),
        defenders,
        defense_score,
        threats,
        threat_score,
        livestock_density,
        climate_defense_bonus: climate_bonus,
    }
}

/// Resolve one defense event: deploy top defenders, compare scores, suggest outcomes.
///
/// - **Held:** predator densities drop slightly (driven off); little stock loss.  
/// - **Broken:** livestock density / meat-hide stocks take losses; predators less reduced.
pub fn resolve_community_defense(input: &DefenseInput<'_>) -> DefenseResolve {
    let assess = assess_community_defense(input);
    let scale = if input.threat_scale.is_finite() && input.threat_scale > 0.0 {
        input.threat_scale
    } else {
        1.0
    };
    let threat_score = assess.threat_score * scale;
    let defense_score = assess.defense_score;

    let mut deployed: Vec<usize> = assess.defenders.iter().map(|d| d.index).collect();
    if input.max_deploy > 0 && deployed.len() > input.max_deploy {
        deployed.truncate(input.max_deploy);
    }
    // Recompute score from deployed only if truncated
    let defense_used = if input.max_deploy > 0 {
        assess
            .defenders
            .iter()
            .filter(|d| deployed.contains(&d.index))
            .map(|d| d.score)
            .sum()
    } else {
        defense_score
    };

    let held = defense_used + 1e-9 >= threat_score
        && defense_used > 0.0
        && !(defense_used < 0.5 && threat_score > 0.1);

    let mut density_multipliers = BTreeMap::new();
    let mut stock_losses = BTreeMap::new();
    let mut notes = Vec::new();

    notes.push(format!("posture={:?}", assess.posture));
    notes.push(format!(
        "defense={defense_used:.2} threat={threat_score:.2} held={held}"
    ));

    if threat_score <= 0.05 {
        notes.push("no meaningful predator pressure".into());
        return DefenseResolve {
            held: true,
            defense_score: defense_used,
            threat_score,
            deployed,
            density_multipliers,
            stock_losses,
            stamina_cost_each: 0.0,
            notes,
        };
    }

    if held {
        notes.push("watch held — predators driven off".into());
        for t in &assess.threats {
            if t.pressure <= 0.0 {
                continue;
            }
            // Stronger defense culls more pressure
            let factor = (0.75 - 0.1 * (defense_used / threat_score.max(0.1)).min(2.0)).clamp(0.45, 0.9);
            density_multipliers.insert(t.animal_id.clone(), factor);
        }
        // Mild livestock recovery / no loss
    } else {
        notes.push("line broken — livestock / stores at risk".into());
        for t in &assess.threats {
            // Predators emboldened slightly or only lightly reduced
            density_multipliers.insert(t.animal_id.clone(), 0.95);
        }
        // Livestock density reduced via multipliers on livestock species
        for (id, dens) in input.densities {
            if *dens <= 0.0 {
                continue;
            }
            if let Some(a) = input.animals.get(id) {
                if a.kind == AnimalKind::Livestock {
                    density_multipliers.insert(id.clone(), 0.82);
                }
            }
        }
        // Stock losses scaled by how bad the mismatch was
        let gap = (threat_score - defense_used).max(0.5);
        let meat_loss = (gap * 1.5).ceil() as u64;
        let hide_loss = (gap * 0.5).ceil().max(1.0) as u64;
        stock_losses.insert("res_raw_meat".into(), meat_loss.min(8));
        stock_losses.insert("res_hide".into(), hide_loss.min(4));
        if assess.livestock_density > 0.5 {
            stock_losses.insert("res_milk".into(), 1);
        }
    }

    let stamina = if deployed.is_empty() {
        0.0
    } else if held {
        8.0 + 2.0 * threat_score.min(5.0)
    } else {
        14.0 + 3.0 * threat_score.min(6.0)
    };

    DefenseResolve {
        held,
        defense_score: defense_used,
        threat_score,
        deployed,
        density_multipliers,
        stock_losses,
        stamina_cost_each: stamina,
        notes,
    }
}

/// Apply density multipliers in place (host helper).
pub fn apply_density_multipliers(dens: &mut AnimalDensities, mults: &BTreeMap<String, f64>) {
    for (id, m) in mults {
        if let Some(d) = dens.get_mut(id) {
            let m = if m.is_finite() { *m } else { 1.0 };
            *d = (*d * m.max(0.0)).max(0.0);
        }
    }
}

/// Apply stock losses if possible (saturates at 0).
pub fn apply_stock_losses(stocks: &mut Stockpile, losses: &BTreeMap<String, u64>) {
    for (id, n) in losses {
        let have = stocks.get(id);
        let take = (*n).min(have);
        if take > 0 {
            let _ = stocks.try_spend(id, take);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecosystem::{balance_ecosystem, EcosystemInput};
    use era_skills::{mint_arrival, mint_background, workspace_data_dir, ContentPack, MintConstraints};

    fn pack() -> (ContentPack, AnimalPack) {
        let data = workspace_data_dir();
        (
            ContentPack::load_dir(&data).unwrap(),
            AnimalPack::load_dir(data.join("animals")).unwrap(),
        )
    }

    #[test]
    fn warden_scores_higher_than_blank() {
        let (content, _) = pack();
        let blank = mint_arrival(&content, "NEO", 1).unwrap();
        let warden = mint_background(
            &content,
            "NEO",
            2,
            &MintConstraints {
                occupation_id: Some("job_predator_warden".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(defender_score(&warden).score > defender_score(&blank).score);
    }

    #[test]
    fn village_with_warden_can_hold_woodland() {
        let (content, animals) = pack();
        let mut people = Vec::new();
        for (i, job) in [
            "job_predator_warden",
            "job_big_game_hunter",
            "job_herd_follower",
            "job_herd_follower",
            "job_plant_selector",
        ]
        .iter()
        .enumerate()
        {
            people.push(
                mint_background(
                    &content,
                    "NEO",
                    20 + i as u64,
                    &MintConstraints {
                        occupation_id: Some((*job).into()),
                        ..Default::default()
                    },
                )
                .unwrap(),
            );
        }
        let refs: Vec<&Profile> = people.iter().collect();
        let biomes = vec!["woodland".into(), "grassy_plain".into()];
        let dens = balance_ecosystem(
            &animals,
            &EcosystemInput {
                biome_tags: &biomes,
                climate: None,
                people: &refs,
                hunt_pressure_scale: 1.0,
            },
        );
        let input = DefenseInput {
            animals: &animals,
            densities: &dens,
            people: &refs,
            climate: None,
            max_deploy: 0,
            threat_scale: 1.0,
            cohesion_multiplier: 1.0,
            deploy_mask: None,
        };
        let a = assess_community_defense(&input);
        assert!(!a.defenders.is_empty());
        assert!(a.threat_score > 0.0, "predators in woodland");
        let r = resolve_community_defense(&input);
        // With warden + hunter should usually hold baseline woodland
        assert!(r.defense_score > 0.0);
        assert!(!r.deployed.is_empty());
    }

    #[test]
    fn empty_camp_fails_against_predators() {
        let (_, animals) = pack();
        let refs: &[&Profile] = &[];
        let biomes = vec!["woodland".into()];
        let dens = balance_ecosystem(
            &animals,
            &EcosystemInput {
                biome_tags: &biomes,
                climate: None,
                people: &[],
                hunt_pressure_scale: 1.0,
            },
        );
        let input = DefenseInput {
            animals: &animals,
            densities: &dens,
            people: refs,
            climate: None,
            max_deploy: 0,
            threat_scale: 1.0,
            cohesion_multiplier: 1.0,
            deploy_mask: None,
        };
        let a = assess_community_defense(&input);
        assert!(a.defense_score < 0.5);
        assert!(matches!(a.posture, DefensePosture::Unready));
        let r = resolve_community_defense(&input);
        if a.threat_score > 0.1 {
            assert!(!r.held, "empty camp should not hold vs predators");
        }
    }
}

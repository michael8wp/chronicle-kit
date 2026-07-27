//! Animal species catalog and biome/climate-balanced ecosystem densities.
//!
//! Animals seed **PVE**: small/large prey and predators. Densities depend on
//! community biome tags, optional climate tech, hunter pressure, and
//! predator–prey ratios — not a global zoo.

use crate::context::ContextState;
use crate::error::JoinError;
use era_skills::{Profile, Rank};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Ecological / PVE role of a species.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum AnimalKind {
    /// Small wild prey (hare, etc.).
    PreySmall,
    /// Large wild prey (deer, boar, aurochs).
    PreyLarge,
    /// Wild predators (wolf, bear, lion).
    Predator,
    /// Domestic / herded animals.
    Livestock,
}

/// Host-facing danger hints (host scales `threat` into body damage / encounter tables).
///
/// **Engagement is never skill-gated.** `hunt_skill_id` / `min_hunt_rank` are recommendations
/// for UI warnings, yield modifiers, or mentor tips — a blank arrival may still attack a bear.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnimalDanger {
    /// Relative threat score (≥ 0). Underprepared hunters still take full threat.
    #[serde(default)]
    pub threat: f64,
    /// *Recommended* minimum hunt rank (advisory only — not a hard gate).
    #[serde(default)]
    pub min_hunt_rank: Option<Rank>,
    /// *Recommended* skill for safer/more effective hunts (advisory only).
    #[serde(default)]
    pub hunt_skill_id: Option<String>,
}

/// Species definition from `data/animals/`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnimalDef {
    /// `animal_*` id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Prey / predator / livestock.
    pub kind: AnimalKind,
    /// First era in reference packs.
    pub era_introduced: String,
    /// Biomes where the species thrives.
    pub biome_tags: Vec<String>,
    /// Base relative density when biome matches.
    pub base_density: f64,
    /// Predator: preferred prey species.
    #[serde(default)]
    pub prey_preference: Vec<String>,
    /// Predator: max share of preferred-prey density.
    #[serde(default)]
    pub predator_ratio: Option<f64>,
    /// PVE danger hints.
    #[serde(default)]
    pub danger: Option<AnimalDanger>,
    /// Resource yields on successful harvest (`res_*` → count).
    #[serde(default)]
    pub yields: BTreeMap<String, u64>,
    /// Free tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Optional prose.
    #[serde(default)]
    pub description: Option<String>,
}

/// Loaded animal catalog.
#[derive(Debug, Clone, Default)]
pub struct AnimalPack {
    by_id: BTreeMap<String, AnimalDef>,
}

impl AnimalPack {
    /// Load JSON arrays under `dir`.
    pub fn load_dir(dir: impl AsRef<Path>) -> Result<Self, JoinError> {
        let dir = dir.as_ref();
        let mut by_id = BTreeMap::new();
        if !dir.is_dir() {
            return Ok(Self { by_id });
        }
        for entry in fs::read_dir(dir).map_err(|e| JoinError::Io {
            path: dir.to_path_buf(),
            source: e,
        })? {
            let entry = entry.map_err(|e| JoinError::Io {
                path: dir.to_path_buf(),
                source: e,
            })?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let text = fs::read_to_string(&path).map_err(|e| JoinError::Io {
                path: path.clone(),
                source: e,
            })?;
            let arr: Vec<AnimalDef> = serde_json::from_str(&text).map_err(|e| JoinError::Parse {
                path: path.clone(),
                message: e.to_string(),
            })?;
            for def in arr {
                if by_id.insert(def.id.clone(), def).is_some() {
                    return Err(JoinError::Other(format!(
                        "duplicate animal in {}",
                        path.display()
                    )));
                }
            }
        }
        Ok(Self { by_id })
    }

    /// Lookup.
    pub fn get(&self, id: &str) -> Option<&AnimalDef> {
        self.by_id.get(id)
    }

    /// Require.
    pub fn require(&self, id: &str) -> Result<&AnimalDef, JoinError> {
        self.get(id)
            .ok_or_else(|| JoinError::Other(format!("unknown animal `{id}`")))
    }

    /// All species.
    pub fn iter(&self) -> impl Iterator<Item = &AnimalDef> {
        self.by_id.values()
    }

    /// By kind.
    pub fn by_kind(&self, kind: AnimalKind) -> Vec<&AnimalDef> {
        self.by_id.values().filter(|a| a.kind == kind).collect()
    }

    /// Species that list any of `biomes`.
    pub fn for_biomes(&self, biomes: &[String]) -> Vec<&AnimalDef> {
        self.by_id
            .values()
            .filter(|a| {
                a.biome_tags.iter().any(|b| biomes.iter().any(|x| x == b))
                    || a.biome_tags.iter().any(|b| b == "general")
            })
            .collect()
    }

    /// Count.
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// Empty?
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

/// Inputs for balancing animal densities in a place.
#[derive(Debug, Clone)]
pub struct EcosystemInput<'a> {
    /// Biome tags for this community / cell (host worldgen).
    pub biome_tags: &'a [String],
    /// Optional local climate (tech can boost livestock, hunting pressure).
    pub climate: Option<&'a ContextState>,
    /// Profiles present (residents preferred for hunt pressure).
    pub people: &'a [&'a Profile],
    /// Extra hunt pressure multiplier (host event: feast, cull). Default 1.0.
    pub hunt_pressure_scale: f64,
}

impl Default for EcosystemInput<'_> {
    fn default() -> Self {
        Self {
            biome_tags: &[],
            climate: None,
            people: &[],
            hunt_pressure_scale: 1.0,
        }
    }
}

/// Derived relative density per animal id (not absolute headcount).
///
/// Host multiplies by area / seed to spawn instances.
pub type AnimalDensities = BTreeMap<String, f64>;

fn biome_match_score(animal: &AnimalDef, biomes: &[String]) -> f64 {
    if biomes.is_empty() {
        return if animal.biome_tags.iter().any(|b| b == "general") {
            0.5
        } else {
            0.0
        };
    }
    let hits = animal
        .biome_tags
        .iter()
        .filter(|b| biomes.iter().any(|x| x == *b) || *b == "general")
        .count();
    if hits == 0 {
        0.0
    } else {
        1.0
    }
}

fn count_hunters(people: &[&Profile]) -> (usize, usize) {
    // big-game capable vs small-game
    let mut small = 0;
    let mut big = 0;
    for p in people {
        if p.has_skill_at("skill_big_game_hunting", Rank::Basic)
            || p.has_skill_at("skill_predator_hunting", Rank::Basic)
        {
            big += 1;
        }
        if p.has_skill_at("skill_hunting_small_game", Rank::Basic)
            || p.tags.iter().any(|t| t == "hunter")
        {
            small += 1;
        }
    }
    (small, big)
}

fn climate_livestock_bonus(climate: Option<&ContextState>) -> f64 {
    let Some(c) = climate else {
        return 1.0;
    };
    let mut b = 1.0;
    if c.has_tech("tech_early_agriculture") {
        b += 0.15;
    }
    if c.has_tech("tech_animal_products") {
        b += 0.2;
    }
    if c.has_tech("tech_plow") {
        b += 0.15;
    }
    b
}

fn climate_wild_pressure(climate: Option<&ContextState>) -> f64 {
    // More settlement tech → slightly fewer wild large prey near town
    let Some(c) = climate else {
        return 1.0;
    };
    let mut m = 1.0;
    if c.has_tech("tech_walled_settlement") {
        m *= 0.85;
    }
    if c.has_tech("tech_plow") {
        m *= 0.9;
    }
    m
}

/// Balance animal densities for biomes + climate + local hunters.
///
/// 1. Seed prey/livestock from biome × base_density × climate.  
/// 2. Apply hunting pressure from local hunter skills.  
/// 3. Cap predators by preferred-prey density × `predator_ratio`.
pub fn balance_ecosystem(animals: &AnimalPack, input: &EcosystemInput<'_>) -> AnimalDensities {
    let (small_hunters, big_hunters) = count_hunters(input.people);
    let livestock_bonus = climate_livestock_bonus(input.climate);
    let wild_mult = climate_wild_pressure(input.climate);
    let hunt_scale = if input.hunt_pressure_scale.is_finite() && input.hunt_pressure_scale > 0.0 {
        input.hunt_pressure_scale
    } else {
        1.0
    };

    let mut dens: AnimalDensities = BTreeMap::new();

    // Pass 1: prey + livestock
    for a in animals.iter() {
        if matches!(a.kind, AnimalKind::Predator) {
            continue;
        }
        let score = biome_match_score(a, input.biome_tags);
        if score <= 0.0 {
            continue;
        }
        let mut d = a.base_density.max(0.0) * score;
        match a.kind {
            AnimalKind::Livestock => d *= livestock_bonus,
            AnimalKind::PreySmall => {
                d *= wild_mult;
                let pressure = 1.0 + 0.08 * small_hunters as f64 * hunt_scale;
                d /= pressure;
            }
            AnimalKind::PreyLarge => {
                d *= wild_mult;
                let pressure = 1.0 + 0.12 * big_hunters as f64 * hunt_scale;
                d /= pressure;
            }
            AnimalKind::Predator => {}
        }
        dens.insert(a.id.clone(), d.max(0.0));
    }

    // Pass 2: predators capped by prey
    for a in animals.iter() {
        if a.kind != AnimalKind::Predator {
            continue;
        }
        let score = biome_match_score(a, input.biome_tags);
        if score <= 0.0 {
            continue;
        }
        let mut prey_sum = 0.0;
        if a.prey_preference.is_empty() {
            prey_sum = dens
                .iter()
                .filter_map(|(id, d)| {
                    animals.get(id).and_then(|sp| {
                        if matches!(sp.kind, AnimalKind::PreySmall | AnimalKind::PreyLarge) {
                            Some(*d)
                        } else {
                            None
                        }
                    })
                })
                .sum();
        } else {
            for pid in &a.prey_preference {
                prey_sum += dens.get(pid).copied().unwrap_or(0.0);
            }
        }
        let ratio = a.predator_ratio.unwrap_or(0.1).clamp(0.0, 1.0);
        let cap = prey_sum * ratio;
        let mut d = a.base_density.max(0.0) * score * wild_mult;
        d = d.min(cap);
        let pressure = 1.0 + 0.1 * big_hunters as f64 * hunt_scale;
        d /= pressure;
        dens.insert(a.id.clone(), d.max(0.0));
    }

    dens
}

/// Whether the profile may **engage** this species.
///
/// Always `true`. Skill never blocks PVE engagement — certain death is a player choice.
/// Hosts must not use skill checks as hard gates for starting an encounter.
pub fn may_engage_species(_profile: &Profile, _animal: &AnimalDef) -> bool {
    true
}

/// Soft readiness: holds the *recommended* hunt skill at the *recommended* rank.
///
/// Use for tips, yield bonuses, or HUD warnings only — **never** to forbid engagement.
/// See [`may_engage_species`].
pub fn has_recommended_hunt_skill(profile: &Profile, animal: &AnimalDef) -> bool {
    let Some(danger) = &animal.danger else {
        return true;
    };
    let Some(skill) = &danger.hunt_skill_id else {
        return true;
    };
    let rank = danger.min_hunt_rank.unwrap_or(Rank::Basic);
    profile.has_skill_at(skill, rank)
}

/// Legacy name for engagement. Always `true` (skill never gates).
///
/// Prefer [`may_engage_species`]. Do **not** treat the old “competent” meaning as a block.
pub fn can_hunt_species(profile: &Profile, animal: &AnimalDef) -> bool {
    may_engage_species(profile, animal)
}

/// Harvest yields if hunt succeeds (host still runs encounter / body damage).
///
/// Hosts may reduce yields when [`has_recommended_hunt_skill`] is false; the kit does not.
pub fn harvest_yields(animal: &AnimalDef) -> &BTreeMap<String, u64> {
    &animal.yields
}

/// Relative PVE threat for host encounter tables (independent of hunter skill).
pub fn species_threat(animal: &AnimalDef) -> f64 {
    animal
        .danger
        .as_ref()
        .map(|d| if d.threat.is_finite() { d.threat.max(0.0) } else { 0.0 })
        .unwrap_or(0.0)
}

/// Summary line for host debug / HUD.
pub fn ecosystem_summary(dens: &AnimalDensities, animals: &AnimalPack) -> Vec<String> {
    let mut lines: Vec<(f64, String)> = dens
        .iter()
        .filter_map(|(id, d)| {
            if *d <= 0.001 {
                return None;
            }
            let name = animals.get(id).map(|a| a.name.as_str()).unwrap_or(id);
            let kind = animals
                .get(id)
                .map(|a| format!("{:?}", a.kind))
                .unwrap_or_default();
            Some((*d, format!("{name} ({kind}) dens={d:.3}")))
        })
        .collect();
    lines.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    lines.into_iter().map(|(_, s)| s).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::{mint_background, workspace_data_dir, MintConstraints};

    fn pack() -> AnimalPack {
        AnimalPack::load_dir(workspace_data_dir().join("animals")).unwrap()
    }

    #[test]
    fn load_animals() {
        let p = pack();
        assert!(p.get("animal_deer").is_some());
        assert!(p.get("animal_wolf").is_some());
        assert!(p.get("animal_lion").is_some());
        assert!(!p.by_kind(AnimalKind::Predator).is_empty());
        assert!(!p.by_kind(AnimalKind::PreyLarge).is_empty());
    }

    #[test]
    fn woodland_has_deer_and_wolf_capped() {
        let animals = pack();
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
        let deer = dens.get("animal_deer").copied().unwrap_or(0.0);
        let wolf = dens.get("animal_wolf").copied().unwrap_or(0.0);
        assert!(deer > 0.0, "deer in woodland");
        assert!(wolf > 0.0 && wolf < deer, "wolves capped below deer prey");
    }

    #[test]
    fn hunters_reduce_prey_density() {
        let animals = pack();
        let content = era_skills::ContentPack::load_dir(workspace_data_dir()).unwrap();
        let mut hunters = Vec::new();
        for i in 0..6 {
            let p = mint_background(
                &content,
                "NEO",
                50 + i,
                &MintConstraints {
                    occupation_id: Some("job_big_game_hunter".into()),
                    ..Default::default()
                },
            );
            if let Ok(p) = p {
                hunters.push(p);
            }
        }
        // fallback if job missing during partial checkout
        let refs: Vec<&Profile> = hunters.iter().collect();
        let biomes = vec!["woodland".into()];
        let base = balance_ecosystem(
            &animals,
            &EcosystemInput {
                biome_tags: &biomes,
                climate: None,
                people: &[],
                hunt_pressure_scale: 1.0,
            },
        );
        let hunted = balance_ecosystem(
            &animals,
            &EcosystemInput {
                biome_tags: &biomes,
                climate: None,
                people: &refs,
                hunt_pressure_scale: 1.0,
            },
        );
        let d0 = base.get("animal_deer").copied().unwrap_or(0.0);
        let d1 = hunted.get("animal_deer").copied().unwrap_or(0.0);
        if !refs.is_empty() {
            assert!(d1 <= d0, "hunters should not increase deer dens");
        }
    }

    #[test]
    fn arid_plain_no_lynx() {
        let animals = pack();
        let biomes = vec!["arid_plain".into()];
        let dens = balance_ecosystem(
            &animals,
            &EcosystemInput {
                biome_tags: &biomes,
                climate: None,
                people: &[],
                hunt_pressure_scale: 1.0,
            },
        );
        assert_eq!(dens.get("animal_lynx").copied().unwrap_or(0.0), 0.0);
    }

    #[test]
    fn unskilled_may_engage_apex_predators() {
        let animals = pack();
        let content = era_skills::ContentPack::load_dir(workspace_data_dir()).unwrap();
        // Blank arrival: no hunt skills.
        let blank = era_skills::mint_arrival(&content, "NEO", 7).unwrap();
        let bear = animals.require("animal_brown_bear").unwrap();
        let lion = animals.require("animal_lion").unwrap();
        assert!(may_engage_species(&blank, bear));
        assert!(may_engage_species(&blank, lion));
        assert!(can_hunt_species(&blank, bear), "legacy name always allows");
        assert!(!has_recommended_hunt_skill(&blank, bear));
        assert!(!has_recommended_hunt_skill(&blank, lion));
        assert!(species_threat(bear) >= 1.0);
    }
}

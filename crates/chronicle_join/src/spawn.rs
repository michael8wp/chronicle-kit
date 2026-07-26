//! Spawn: Profile + body template → BodyState + ActionAllowList.

use crate::error::JoinError;
use crate::template::{BodyTemplatePack, MinMax};
use era_skills::Profile;
use rand::Rng;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use vital_graph::{BodyState, Channels};

/// Skills that unlock the `"eat"` action kind (v0).
pub const FOOD_SKILLS: &[&str] = &[
    "skill_early_plant_cultivation",
    "skill_root_digger",
    "skill_gathering_edible_plants",
    "skill_animal_domestication",
];

/// Host-advisory set of action kinds the profile may use.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActionAllowList {
    /// Canonical kinds: `"eat"`, `"take_damage"`, `"rest"`.
    pub kinds: BTreeSet<String>,
}

impl ActionAllowList {
    /// Whether `kind` is permitted.
    pub fn permits_kind(&self, kind: &str) -> bool {
        self.kinds.contains(kind)
    }
}

/// Spawn configuration.
#[derive(Debug, Clone)]
pub struct SpawnConfig {
    /// Body template id (e.g. `humanoid_default`).
    pub template_id: String,
    /// Override RNG seed; default uses `profile.seed`.
    pub vital_seed: Option<u64>,
}

/// Result of spawning a profile into a body.
#[derive(Debug, Clone)]
pub struct Spawned {
    /// Cloned profile.
    pub profile: Profile,
    /// Initial body state.
    pub body: BodyState,
    /// Host-advisory allow-list.
    pub allowed_actions: ActionAllowList,
}

/// Map profile → body using a template (normative design algorithm).
pub fn spawn(
    templates: &BodyTemplatePack,
    profile: &Profile,
    config: &SpawnConfig,
) -> Result<Spawned, JoinError> {
    let template =
        templates
            .get(&config.template_id)
            .ok_or_else(|| JoinError::UnknownTemplate {
                id: config.template_id.clone(),
            })?;

    let seed = config.vital_seed.unwrap_or(profile.seed);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);

    let mut limits = template.limits.clone();
    let mut rates = template.rates.clone();

    // Tag multipliers in sorted tag order
    let mut tags = profile.tags.clone();
    tags.sort();
    for tag in &tags {
        if let Some(m) = template.tag_multipliers.get(tag) {
            rates.fatigue_per_tick *= m.fatigue_per_tick.unwrap_or(1.0);
            rates.stamina_regen_per_tick *= m.stamina_regen_per_tick.unwrap_or(1.0);
            rates.hunger_per_tick *= m.hunger_per_tick.unwrap_or(1.0);
            rates.thirst_per_tick *= m.thirst_per_tick.unwrap_or(1.0);
            limits.max_health *= m.max_health.unwrap_or(1.0);
            limits.max_stamina *= m.max_stamina.unwrap_or(1.0);
        }
    }

    // Roll starting channels in fixed order
    let channels = Channels {
        health: lerp(&template.starting.health, rng.gen::<f64>()),
        stamina: lerp(&template.starting.stamina, rng.gen::<f64>()),
        hunger: lerp(&template.starting.hunger, rng.gen::<f64>()),
        thirst: lerp(&template.starting.thirst, rng.gen::<f64>()),
        fatigue: lerp(&template.starting.fatigue, rng.gen::<f64>()),
    };

    let body = BodyState::new(channels, limits, rates, true, 0);

    let allowed_actions = build_allow_list(profile);

    Ok(Spawned {
        profile: profile.clone(),
        body,
        allowed_actions,
    })
}

fn lerp(mm: &MinMax, u: f64) -> f64 {
    // u in [0, 1) from rng.gen
    if (mm.max - mm.min).abs() < f64::EPSILON {
        return mm.min;
    }
    mm.min + (mm.max - mm.min) * u
}

fn build_allow_list(profile: &Profile) -> ActionAllowList {
    let mut kinds = BTreeSet::new();
    kinds.insert("take_damage".into());
    kinds.insert("rest".into());

    let has_food_tag = profile.tags.iter().any(|t| t == "food");
    let has_food_skill = profile
        .skill_ids
        .iter()
        .any(|s| FOOD_SKILLS.iter().any(|f| f == s));
    if has_food_tag || has_food_skill {
        kinds.insert("eat".into());
    }

    ActionAllowList { kinds }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::template::BodyTemplatePack;
    use era_skills::{mint, workspace_data_dir, ContentPack, MintConstraints};

    #[test]
    fn spawn_land_steward_seed_stable() {
        let data = workspace_data_dir();
        let pack = ContentPack::load_dir(&data).unwrap();
        let templates = BodyTemplatePack::load_dir(data.join("body_templates")).unwrap();
        let constraints = MintConstraints {
            occupation_id: Some("job_land_steward_generalist".into()),
            ..Default::default()
        };
        let profile = mint(&pack, "NEO", 42, &constraints).unwrap();
        let a = spawn(
            &templates,
            &profile,
            &SpawnConfig {
                template_id: "humanoid_default".into(),
                vital_seed: Some(42),
            },
        )
        .unwrap();
        let b = spawn(
            &templates,
            &profile,
            &SpawnConfig {
                template_id: "humanoid_default".into(),
                vital_seed: Some(42),
            },
        )
        .unwrap();
        assert_eq!(a.body.channels.health, b.body.channels.health);
        assert_eq!(a.body.channels.stamina, b.body.channels.stamina);
        assert!(a.allowed_actions.permits_kind("eat"));
        assert!(a.allowed_actions.permits_kind("rest"));
        assert!(a.allowed_actions.permits_kind("take_damage"));
        // laborer + food multipliers
        assert!((a.body.rates.hunger_per_tick - 0.95).abs() < 1e-9);
        assert!((a.body.rates.fatigue_per_tick - 0.275).abs() < 1e-9); // 0.25 * 1.1
        assert!((a.body.rates.stamina_regen_per_tick - 1.05).abs() < 1e-9);
        assert_eq!(a.body.channels.health, 100.0);
    }
}

//! Thin join between identity mint and body runtime.
//!
//! Food resolve (Model A) and [`spawn`] Profile → BodyState + allow-list.
//! See workspace design: mint → spawn → apply → tick.

#![deny(missing_docs)]

mod compare;
mod error;
mod food;
mod spawn;
mod template;

pub use compare::{f64_eq, f64_near, F64_ABS_EPSILON};
pub use error::JoinError;
pub use food::{resolve_food, FoodDef, FoodEffects, FoodPack};
pub use spawn::{spawn, ActionAllowList, SpawnConfig, Spawned, FOOD_SKILLS};
pub use template::{BodyTemplate, BodyTemplatePack, MinMax, RateMultipliers, StartingRanges};

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Workspace `data/` path (via era_skills helper).
pub fn workspace_data_dir() -> std::path::PathBuf {
    era_skills::workspace_data_dir()
}

#[cfg(test)]
mod integration {
    use super::*;
    use era_skills::{mint, ContentPack, MintConstraints};
    use vital_graph::Action;

    #[test]
    fn mint_spawn_eat_damage_tick() {
        let data = workspace_data_dir();
        let pack = ContentPack::load_dir(&data).unwrap();
        let templates = BodyTemplatePack::load_dir(data.join("body_templates")).unwrap();
        let foods = FoodPack::load_dir(data.join("foods")).unwrap();

        let profile = mint(
            &pack,
            "NEO",
            42,
            &MintConstraints {
                occupation_id: Some("job_land_steward_generalist".into()),
                ..Default::default()
            },
        )
        .unwrap();

        let mut spawned = spawn(
            &templates,
            &profile,
            &SpawnConfig {
                template_id: "humanoid_default".into(),
                vital_seed: Some(42),
            },
        )
        .unwrap();

        assert!(spawned.allowed_actions.permits_kind("eat"));
        let eat = resolve_food(&foods, "food_grain").unwrap();
        spawned.body.apply(&eat).unwrap();
        spawned
            .body
            .apply(&Action::TakeDamage { amount: 10.0 })
            .unwrap();
        spawned.body.tick(10).unwrap();
        assert!(spawned.body.alive);
        assert_eq!(spawned.body.tick, 10);
        assert!(f64_eq(spawned.body.channels.health, 90.0));
    }
}

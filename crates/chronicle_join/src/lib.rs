//! Thin join between identity mint and body runtime + economy surface.
//!
//! Food resolve, [`spawn`], context/`can_use`, **resources/currency**, **craft**,
//! and **labor health / era transition** readiness.
//! See workspace design: mint → spawn → apply → tick → economy loops.

#![deny(missing_docs)]

mod community;
mod compare;
mod context;
mod craft;
mod error;
mod food;
mod items;
mod labor;
mod resources;
mod spawn;
mod template;

pub use community::{
    community_presence_summary, community_roster_labels, community_sample,
    derive_community_context, derive_community_tech_flags, derive_context_from_residents,
    CommunityDensityConfig, CommunityPresenceSummary,
};
pub use compare::{f64_eq, f64_near, F64_ABS_EPSILON};
pub use context::{
    can_use, can_use_with_pack, context_from_population, derive_tech_flags, rank_effectiveness,
    ContextDeriveConfig, ContextPack, ContextState, DenyReason, SkillReq, TechAccess, UseOutcome,
    UseRequirement, DEFAULT_CONTEXT_MIN_FRACTION, DEFAULT_FRONTIER_EFFECTIVENESS_BONUS,
};
pub use craft::{
    can_craft, can_craft_skills, can_craft_stocks, craft, derive_common_item_classes, find_crafters,
    is_commonly_available, is_commonly_available_item, missing_craft_skills, RecipeDef, RecipePack,
    RecipeSkillReq,
};
pub use error::JoinError;
pub use food::{resolve_food, FoodDef, FoodEffects, FoodPack};
pub use items::{
    derive_context_item_classes, item_is_commonly_available, items_for_profile_occupation,
    resolve_consume, use_requirement_for_item, ConsumeEffects, ItemClassDef, ItemClassPack,
    ItemDomain, ItemKind, ItemSkillHint,
};
pub use labor::{
    count_matching, economy_health, era_transition_readiness, EconomyGap, EconomyReport,
};
pub use resources::{
    era_resource_baselines, CurrencyLedger, ResourceDef, ResourcePack, Stockpile,
};
pub use spawn::{spawn, ActionAllowList, SpawnConfig, Spawned, FOOD_SKILLS};
pub use template::{BodyTemplate, BodyTemplatePack, MinMax, RateMultipliers, StartingRanges};

// Career helpers (re-export) — pass `context.tech_flags` as the tech set.
pub use era_skills::{
    advance_occupation, can_advance_occupation, can_enter_apprentice, eligible_occupations,
    enter_apprentice, export_passport, import_passport, leave_occupation, mint_arrival,
    mint_arrival_with_heritage, mint_background, passport_from_json, passport_to_json,
    residents_of, travelers_in, CareerError, CommunityMembership, OccupationStage, Passport,
    PassportError, ResidencyStatus, PASSPORT_SCHEMA_VERSION,
};

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Workspace `data/` path (via era_skills helper).
pub fn workspace_data_dir() -> std::path::PathBuf {
    era_skills::workspace_data_dir()
}

#[cfg(test)]
mod integration {
    use super::*;
    use era_skills::{mint, ContentPack, MintConstraints, Profile};
    use serde::Deserialize;
    use vital_graph::{Action, Channels};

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

    /// Definition-of-done golden: default mint seed 42 → spawn → eat → damage → tick(10).
    #[test]
    fn golden_mint_tick() {
        #[derive(Deserialize)]
        struct Golden {
            expected: Expected,
            compare: Compare,
        }
        #[derive(Deserialize)]
        struct Expected {
            profile: Profile,
            body_after: BodyAfter,
        }
        #[derive(Deserialize)]
        struct BodyAfter {
            channels: Channels,
            alive: bool,
            tick: u64,
        }
        #[derive(Deserialize)]
        struct Compare {
            f64_abs_epsilon: f64,
        }

        let data = workspace_data_dir();
        let fixture = data.join("fixtures/mint_tick_golden.json");
        let golden: Golden =
            serde_json::from_str(&std::fs::read_to_string(&fixture).expect("golden file"))
                .expect("golden json");

        let pack = ContentPack::load_dir(&data).unwrap();
        let templates = BodyTemplatePack::load_dir(data.join("body_templates")).unwrap();
        let foods = FoodPack::load_dir(data.join("foods")).unwrap();

        let profile = mint(&pack, "NEO", 42, &MintConstraints::default()).unwrap();
        let mut spawned = spawn(
            &templates,
            &profile,
            &SpawnConfig {
                template_id: "humanoid_default".into(),
                vital_seed: None,
            },
        )
        .unwrap();
        // Match mint_and_tick: eat only when occupation allows it.
        if spawned.allowed_actions.permits_kind("eat") {
            let eat = resolve_food(&foods, "food_grain").unwrap();
            spawned.body.apply(&eat).unwrap();
        }
        spawned
            .body
            .apply(&Action::TakeDamage { amount: 10.0 })
            .unwrap();
        spawned.body.tick(10).unwrap();

        assert_eq!(spawned.profile, golden.expected.profile);
        assert_eq!(spawned.body.alive, golden.expected.body_after.alive);
        assert_eq!(spawned.body.tick, golden.expected.body_after.tick);
        let eps = golden.compare.f64_abs_epsilon;
        let c = &spawned.body.channels;
        let e = &golden.expected.body_after.channels;
        assert!((c.health - e.health).abs() <= eps);
        assert!((c.stamina - e.stamina).abs() <= eps);
        assert!((c.hunger - e.hunger).abs() <= eps);
        assert!((c.thirst - e.thirst).abs() <= eps);
        assert!((c.fatigue - e.fatigue).abs() <= eps);
    }
}

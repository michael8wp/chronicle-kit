//! Thin join between identity mint and body runtime + economy surface.
//!
//! Food resolve, [`spawn`], context/`can_use`, **resources/currency**, **craft**,
//! **labor health / era transition**, **animal ecosystems** (PVE densities),
//! **skill documents** (quality / forge / archive §7), **community defense**,
//! **standing/cohesion**, **governance**, **world snapshot** (+ extensions v1),
//! **inventory bags**, **calendar**, **place graph**, **contracts**,
//! **people-conflict** hooks, and **persona anchors** (generator-agnostic).
//! See workspace design: mint → spawn → apply → tick → economy loops.

#![deny(missing_docs)]

mod balance;
mod calendar;
mod community;
mod conflict;
mod contracts;
mod place;
mod compare;
mod context;
mod craft;
mod defense;
mod ecosystem;
mod error;
mod food;
mod governance;
mod inventory;
mod items;
mod knowledge;
mod labor;
mod persona;
mod resources;
mod snapshot;
mod social;
mod spawn;
mod template;

pub use balance::{
    apply_influence_intensity, audit_biome_economy, biome_match_score, effective_abundance,
    era_transition_readiness_scaled, influence_intensity_for_era, mint_background_with_influence,
    occupation_influence_weights, occupation_place_signal, occupation_place_weight,
    place_richness_index, scale_transition_resource_floors, seed_stocks_for_biomes,
    suggested_levy_from_private, suggested_tribute, BiomeEconomyAudit, DEFAULT_LEVY_FRACTION,
    INFLUENCE_INTENSITY_BASE, INFLUENCE_INTENSITY_LEADERSHIP_BRZ,
    INFLUENCE_INTENSITY_LEADERSHIP_CLA_PLUS, INFLUENCE_INTENSITY_LEADERSHIP_IRN,
    OCCUPATION_INFLUENCE_FLOOR,
};
pub use calendar::{
    active_festivals, civil_date, format_civil_date, levy_season_scale, scale_for_crop,
    scale_qty_for_hunt, scale_yields_for_hunt, season_factors_at, seasonal_richness,
    tick_at_absolute_day, ticks_to_next_season, CalendarConfig, CivilDate, FestivalWindow,
    SeasonDef, SeasonFactors, DEFAULT_DAYS_PER_SEASON, DEFAULT_TICKS_PER_DAY,
};
pub use community::{
    community_presence_summary, community_roster_labels, community_sample,
    derive_community_context, derive_community_tech_flags, derive_context_from_residents,
    CommunityDensityConfig, CommunityPresenceSummary,
};
pub use compare::{f64_eq, f64_near, F64_ABS_EPSILON};
pub use conflict::{
    report_contract_breach, report_incident, severity_from_damage, ConflictBook, ConflictFallout,
    ConflictIncident, ConflictKind, ConflictParty, ConflictPartyKind, Feud,
};
pub use contracts::{
    can_afford_terms, transfer_terms, Contract, ContractBook, ContractKind, ContractParty,
    ContractState, ContractTerm, PartyAssets, PartyKind,
};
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
pub use defense::{
    apply_density_multipliers, apply_stock_losses, assess_community_defense, defender_score,
    resolve_community_defense, DefenseAssessment, DefenseInput, DefensePosture, DefenseResolve,
    DefenderEntry, ThreatEntry,
};
pub use ecosystem::{
    balance_ecosystem, can_hunt_species, ecosystem_summary, harvest_yields,
    has_recommended_hunt_skill, may_engage_species, species_threat, AnimalDanger, AnimalDef,
    AnimalDensities, AnimalKind, AnimalPack, EcosystemInput,
};
pub use error::JoinError;
pub use food::{resolve_food, FoodDef, FoodEffects, FoodPack};
pub use inventory::{
    deposit_crafted, levy_items, transfer_items, transfer_items_all, tribute_items, InventoryBag,
    InventoryLine, InventoryProvenance, ProvenanceKind,
};
pub use governance::{
    collect_community_ids, empire_snapshot, levy_currency, levy_resources, rank_seat_candidates,
    rank_seat_seek_targets, seat_competence_score, suggest_next_standing_goal, transfer_tribute,
    CommunityTreasury, ExecutiveSeat, MultiClimate, SeatCandidate, SeatSeekTarget, TreasuryMap,
};
pub use items::{
    derive_context_item_classes, item_is_commonly_available, items_for_profile_occupation,
    resolve_consume, use_requirement_for_item, ConsumeEffects, ItemClassDef, ItemClassPack,
    ItemDomain, ItemKind, ItemSkillHint,
};
pub use knowledge::{
    archive_institution_for_era, can_access_archive, can_inscribe, can_study_document,
    deposit_document, era_has_library, era_has_storehouse_archive, forge_skill_document,
    inscribe_skill, inspect_document, material_cost, material_cost_raw_fallback, min_writer_rank,
    quality_from_writer, source_knows_skill, study_document, withdraw_document, writer_can_inscribe,
    writing_skills_for, ArchiveInstitution, DocumentLocation, ForgeryInspect, KnowledgeArchive,
    RecordMedium, SkillDocument, DEFAULT_ARCHIVE_STANDING, MIN_STUDY_QUALITY,
};
pub use labor::{
    count_matching, economy_health, era_transition_readiness, EconomyGap, EconomyReport,
};
pub use persona::{
    plan_npc_spawn, HostNpc, NpcMintKind, NpcSpawnPlan, NpcSpawnRequest, PersonaAnchors,
};
pub use place::{
    ensure_place, PlaceEdge, PlaceEdgeKind, PlaceGraph, PlaceKind, PlaceNode, PlacePath,
};
pub use resources::{
    era_resource_baselines, CurrencyLedger, ResourceDef, ResourcePack, Stockpile,
};
pub use snapshot::{
    actor_key, export_world_snapshot, import_world_snapshot, import_world_snapshot_with,
    load_world_snapshot_json, load_world_snapshot_json_with, pack_snapshot_extensions,
    world_snapshot_from_json, world_snapshot_to_json, AuthorityImportPolicy, SnapshotActor,
    SnapshotAuthority, SnapshotError, SnapshotExtensionsV1, WorldSnapshot,
    SNAPSHOT_EXTENSIONS_VERSION, WORLD_SNAPSHOT_SCHEMA_VERSION,
};
pub use social::{
    apply_defense_to_cohesion, can_accept_as_resident, defense_cohesion_multiplier, effective_access,
    empire_influence, free_rider_pressure, holding_tier, holdings_at_least, list_community_holdings,
    penalize_harm, primary_community_id, reward_help, subject_id_from_profile, try_accept_as_resident,
    will_craft_for, will_deploy_defense, will_mentor, CommunityCohesion, CommunityHolding,
    HoldingTier, SocialConfig, SocialDeny, SocialMode, Standing, StandingBook, StandingScope,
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

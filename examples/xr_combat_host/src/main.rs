//! Demo: continuous VR/AR-style strikes using kit identity + host weapon feel.
//!
//! ```bash
//! cargo run -p xr_combat_host
//! ```
//!
//! No renderer — prints strike math so hosts can bind OpenXR / WebXR later.

use chronicle_join::{
    may_engage_species, species_threat, spawn, AnimalPack, BodyTemplatePack, SpawnConfig,
};
use era_skills::{mint_arrival, mint_background, ContentPack, MintConstraints};
use vital_graph::Action;
use xr_combat_host::{
    combat_skill_mods, load_feel_packs, resolve_strike, ActorCombatMods, ContactKind,
    ContactReport,
};

fn main() {
    let data = era_skills::workspace_data_dir();
    let pack = ContentPack::load_dir(&data).expect("content");
    let templates =
        BodyTemplatePack::load_dir(data.join("body_templates")).expect("templates");
    let animals = AnimalPack::load_dir(data.join("animals")).expect("animals");
    let (weapons, armor) = load_feel_packs(xr_combat_host::example_data_dir()).expect("feel");

    println!("=== chronicle-kit XR combat host (example) ===");
    println!(
        "kit content {} · weapon feels {} · armor feels {}",
        pack.content_version(),
        weapons.len(),
        armor.len()
    );
    println!("platform target: continuous VR/AR melee (not turn-based)\n");

    let blank = mint_arrival(&pack, "NEO", 42).expect("arrival");
    let hunter = mint_background(
        &pack,
        "NEO",
        7,
        &MintConstraints {
            occupation_id: Some("job_big_game_hunter".into()),
            ..Default::default()
        },
    )
    .expect("hunter");

    let bear = animals.require("animal_brown_bear").expect("bear");
    assert!(
        may_engage_species(&blank, bear),
        "engagement never skill-gated"
    );
    let threat = species_threat(bear);

    let mut blank_body = spawn(
        &templates,
        &blank,
        &SpawnConfig {
            template_id: "humanoid_default".into(),
            vital_seed: Some(1),
        },
    )
    .expect("spawn blank")
    .body;
    let mut hunter_body = spawn(
        &templates,
        &hunter,
        &SpawnConfig {
            template_id: "humanoid_default".into(),
            vital_seed: Some(2),
        },
    )
    .expect("spawn hunter")
    .body;

    // Shared "bear" body for damage sink (host would use animal vitals / instanced HP).
    let mut prey_blank = blank_body.clone();
    let mut prey_hunter = hunter_body.clone();

    let weapon_id = "bone_point";
    let feel = weapons.get(weapon_id).expect("bone_point feel");
    println!(
        "weapon {} grip={:?} length={:.1}m mass={:.2}kg rec_skill={:?}",
        weapon_id,
        feel.grip,
        feel.length_m,
        feel.mass_kg,
        feel.recommended_skill_id
    );
    println!(
        "target {} threat={threat:.2} (unskilled may still engage)\n",
        bear.name
    );

    // Simulated XR frame: 5 m/s tip velocity thrust into the bear.
    let report = ContactReport {
        weapon_class_id: weapon_id.into(),
        impact_speed_mps: 5.0,
        contact: Some(ContactKind::Point),
        defender_blocking: false,
        defender_shield_class_id: None,
        defender_armor_class_ids: vec![],
        target_threat: threat,
    };

    let mods_blank = combat_skill_mods(&blank, feel);
    let mods_hunter = combat_skill_mods(&hunter, feel);

    let strike_blank = resolve_strike(&weapons, &armor, &report, mods_blank);
    let strike_hunter = resolve_strike(&weapons, &armor, &report, mods_hunter);

    apply_all(&mut blank_body, &strike_blank.attacker_actions);
    apply_all(&mut prey_blank, &strike_blank.defender_actions);
    apply_all(&mut hunter_body, &strike_hunter.attacker_actions);
    apply_all(&mut prey_hunter, &strike_hunter.defender_actions);

    println!("[blank arrival] prepared={} dmg={:.2}", mods_blank.prepared, strike_blank.damage_dealt);
    for n in &strike_blank.notes {
        println!("  · {n}");
    }
    println!(
        "  attacker stamina={:.1}  prey health={:.1}",
        blank_body.channels.stamina, prey_blank.channels.health
    );

    println!(
        "\n[big game hunter] prepared={} dmg={:.2}",
        mods_hunter.prepared, strike_hunter.damage_dealt
    );
    for n in &strike_hunter.notes {
        println!("  · {n}");
    }
    println!(
        "  attacker stamina={:.1}  prey health={:.1}",
        hunter_body.channels.stamina, prey_hunter.channels.health
    );

    // Guard blocks with leather shield.
    let guard_report = ContactReport {
        weapon_class_id: "bronze_spear".into(),
        impact_speed_mps: 4.5,
        contact: Some(ContactKind::Point),
        defender_blocking: true,
        defender_shield_class_id: Some("leather_shield".into()),
        defender_armor_class_ids: vec!["bronze_scale".into()],
        target_threat: 1.0,
    };
    let blocked = resolve_strike(&weapons, &armor, &guard_report, ActorCombatMods::default());
    println!("\n[bronze spear vs shield+scale] dmg={:.2}", blocked.damage_dealt);
    for n in &blocked.notes {
        println!("  · {n}");
    }

    println!("\nHost wiring next: OpenXR velocity → ContactReport each physics contact.");
}

fn apply_all(body: &mut vital_graph::BodyState, actions: &[Action]) {
    for a in actions {
        let _ = body.apply(a);
    }
}

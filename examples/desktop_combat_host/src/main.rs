//! Demo: mouse/keyboard continuous combat using the same resolve path as XR.
//!
//! ```bash
//! cargo run -p desktop_combat_host
//! ```
//!
//! No window — scripted MKB events show how a winit/engine host should map input.

use chronicle_join::{
    may_engage_species, species_threat, spawn, AnimalPack, BodyTemplatePack, SpawnConfig,
};
use desktop_combat_host::{
    combat_skill_mods, load_feel_packs, map_desktop_attack, resolve_strike, DesktopAttackIntent,
    DesktopAttackKind, DesktopCombatState, DesktopInputEvent, DesktopKey, DesktopTargetContext,
    MouseButton, DEFAULT_WEAPON_HOTKEYS,
};
use era_skills::{mint_arrival, mint_background, ContentPack, MintConstraints};
use vital_graph::Action;

fn main() {
    let data = era_skills::workspace_data_dir();
    let pack = ContentPack::load_dir(&data).expect("content");
    let templates =
        BodyTemplatePack::load_dir(data.join("body_templates")).expect("templates");
    let animals = AnimalPack::load_dir(data.join("animals")).expect("animals");
    // Shared feel packs with the XR host example.
    let (weapons, armor) = load_feel_packs(xr_combat_host::example_data_dir()).expect("feel");

    println!("=== chronicle-kit desktop combat host (mouse/keyboard) ===");
    println!(
        "kit content {} · weapons {} · armor {}",
        pack.content_version(),
        weapons.len(),
        armor.len()
    );
    println!("platform: flat MKB → same ContactReport / resolve_strike as XR\n");
    println!("hotbar:");
    for (k, id) in DEFAULT_WEAPON_HOTKEYS {
        println!("  [{k}] {id}");
    }
    println!("  LMB click=light  LMB hold=heavy  MMB/thrust mod=thrust  RMB=block\n");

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
    assert!(may_engage_species(&blank, bear));
    let threat = species_threat(bear);
    let target = DesktopTargetContext::animal(threat);

    let mut blank_body = spawn(
        &templates,
        &blank,
        &SpawnConfig {
            template_id: "humanoid_default".into(),
            vital_seed: Some(1),
        },
    )
    .expect("spawn")
    .body;
    let mut hunter_body = spawn(
        &templates,
        &hunter,
        &SpawnConfig {
            template_id: "humanoid_default".into(),
            vital_seed: Some(2),
        },
    )
    .expect("spawn")
    .body;
    let mut prey = blank_body.clone();

    // --- Scripted session: equip spear tip, swing with mouse energy ---
    let mut input = DesktopCombatState::new("stone_knife");
    input.apply_event(&DesktopInputEvent::Key {
        key: DesktopKey::Hotbar2,
        pressed: true,
    });
    assert_eq!(input.weapon_class_id, "bone_point");

    // Player flicks mouse while charging a heavy swing (~0.5s hold).
    input.apply_event(&DesktopInputEvent::MouseButton {
        button: MouseButton::Left,
        pressed: true,
    });
    for _ in 0..30 {
        input.apply_event(&DesktopInputEvent::MouseMove {
            dx: 40.0,
            dy: -25.0,
            dt: 1.0 / 60.0,
        });
        input.tick(1.0 / 60.0);
    }
    input.apply_event(&DesktopInputEvent::MouseButton {
        button: MouseButton::Left,
        pressed: false,
    });
    let heavy = input.attack_on_primary_release(true);
    assert_eq!(heavy.kind, DesktopAttackKind::Heavy);

    let feel = weapons.get(&heavy.weapon_class_id).expect("feel");
    println!(
        "equipped {}  grip={:?}  intent={:?}  mouse_peak={:.0} px/s  hold={:.2}s",
        heavy.weapon_class_id,
        feel.grip,
        heavy.kind,
        heavy.mouse_speed_px_s,
        heavy.hold_duration_s
    );

    let report = map_desktop_attack(&weapons, &heavy, &input.config, &target).expect("map");
    println!(
        "mapped impact_speed={:.2} m/s  contact={:?}  threat={:.2}",
        report.impact_speed_mps, report.contact, report.target_threat
    );

    let strike_blank = resolve_strike(
        &weapons,
        &armor,
        &report,
        combat_skill_mods(&blank, feel),
    );
    let strike_hunter = resolve_strike(
        &weapons,
        &armor,
        &report,
        combat_skill_mods(&hunter, feel),
    );

    apply_all(&mut blank_body, &strike_blank.attacker_actions);
    apply_all(&mut prey, &strike_blank.defender_actions);

    println!(
        "\n[blank MKB heavy] prepared={} dmg={:.2} stamina={:.1} prey_hp={:.1}",
        combat_skill_mods(&blank, feel).prepared,
        strike_blank.damage_dealt,
        blank_body.channels.stamina,
        prey.channels.health
    );
    for n in &strike_blank.notes {
        println!("  · {n}");
    }

    let mut prey2 = hunter_body.clone();
    apply_all(&mut hunter_body, &strike_hunter.attacker_actions);
    apply_all(&mut prey2, &strike_hunter.defender_actions);
    println!(
        "\n[hunter MKB heavy] prepared={} dmg={:.2} stamina={:.1} prey_hp={:.1}",
        combat_skill_mods(&hunter, feel).prepared,
        strike_hunter.damage_dealt,
        hunter_body.channels.stamina,
        prey2.channels.health
    );

    // Quick light click (low mouse) vs charged heavy — same weapon.
    let light = DesktopAttackIntent {
        weapon_class_id: "bone_point".into(),
        kind: DesktopAttackKind::Light,
        mouse_speed_px_s: 200.0,
        hold_duration_s: 0.05,
        hit_confirmed: true,
    };
    let r_light = map_desktop_attack(&weapons, &light, &input.config, &target).unwrap();
    let s_light = resolve_strike(
        &weapons,
        &armor,
        &r_light,
        combat_skill_mods(&hunter, feel),
    );
    println!(
        "\n[hunter light click] impact={:.2} m/s dmg={:.2}",
        r_light.impact_speed_mps, s_light.damage_dealt
    );
    println!(
        "[hunter heavy charge] impact={:.2} m/s dmg={:.2}",
        report.impact_speed_mps, strike_hunter.damage_dealt
    );

    // Block: defender holds RMB (shield).
    let mut blocked_target = target.clone();
    blocked_target.defender_blocking = true;
    blocked_target.defender_shield_class_id = Some("leather_shield".into());
    blocked_target.defender_armor_class_ids = vec!["bronze_scale".into()];
    let thrust = DesktopAttackIntent {
        weapon_class_id: "bronze_spear".into(),
        kind: DesktopAttackKind::Thrust,
        mouse_speed_px_s: 600.0,
        hold_duration_s: 0.0,
        hit_confirmed: true,
    };
    let r_block = map_desktop_attack(
        &weapons,
        &thrust,
        &input.config,
        &blocked_target,
    )
    .unwrap();
    let s_block = resolve_strike(&weapons, &armor, &r_block, Default::default());
    println!(
        "\n[spear thrust vs RMB block+scale] dmg={:.2}",
        s_block.damage_dealt
    );
    for n in &s_block.notes {
        println!("  · {n}");
    }

    println!("\nHost wiring: winit MouseInput/CursorMoved → DesktopInputEvent → map → resolve.");
}

fn apply_all(body: &mut vital_graph::BodyState, actions: &[Action]) {
    for a in actions {
        let _ = body.apply(a);
    }
}

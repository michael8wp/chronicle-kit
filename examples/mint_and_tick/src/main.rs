//! Vertical slice: mint → spawn → eat → damage → tick.
//!
//! ```text
//! cargo run -p mint_and_tick
//! cargo run -p mint_and_tick -- --write-golden
//! ```

use chronicle_join::{
    f64_eq, resolve_food, spawn, BodyTemplatePack, FoodPack, SpawnConfig, Spawned, F64_ABS_EPSILON,
};
use era_skills::{mint, ContentPack, MintConstraints, Profile};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use vital_graph::{Action, BodyState, Channels};

const ERA: &str = "NEO";
const SEED: u64 = 42;
const TEMPLATE: &str = "humanoid_default";
const FOOD: &str = "food_grain";
const DAMAGE: f64 = 10.0;
const TICKS: u64 = 10;

#[derive(Debug, Serialize, Deserialize)]
struct Golden {
    schema_version: u32,
    inputs: GoldenInputs,
    expected: GoldenExpected,
    compare: GoldenCompare,
}

#[derive(Debug, Serialize, Deserialize)]
struct GoldenInputs {
    era_id: String,
    seed: u64,
    constraints: serde_json::Value,
    template_id: String,
    food_id: String,
    take_damage_amount: f64,
    tick_count: u64,
    content_version: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct GoldenExpected {
    profile: Profile,
    body_after: BodyAfter,
}

#[derive(Debug, Serialize, Deserialize)]
struct BodyAfter {
    channels: Channels,
    alive: bool,
    tick: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct GoldenCompare {
    f64_abs_epsilon: f64,
    f64_rel_epsilon: f64,
}

fn main() -> ExitCode {
    let write_golden = env::args().any(|a| a == "--write-golden");
    match run(write_golden) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mint_and_tick failed: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(write_golden: bool) -> Result<(), String> {
    let data = find_data_dir()?;
    let pack = ContentPack::load_dir(&data).map_err(|e| e.to_string())?;
    let templates =
        BodyTemplatePack::load_dir(data.join("body_templates")).map_err(|e| e.to_string())?;
    let foods = FoodPack::load_dir(data.join("foods")).map_err(|e| e.to_string())?;

    let constraints = MintConstraints::default();
    let profile = mint(&pack, ERA, SEED, &constraints).map_err(|e| e.to_string())?;
    let Spawned {
        mut body,
        allowed_actions,
        profile,
    } = spawn(
        &templates,
        &profile,
        &SpawnConfig {
            template_id: TEMPLATE.into(),
            vital_seed: None,
        },
    )
    .map_err(|e| e.to_string())?;

    // Food allow-list depends on occupation tags/skills; craft/shelter mints may omit eat.
    let applied_eat = if allowed_actions.permits_kind("eat") {
        let eat = resolve_food(&foods, FOOD).map_err(|e| e.to_string())?;
        body.apply(&eat).map_err(|e| e.to_string())?;
        true
    } else {
        false
    };
    body.apply(&Action::TakeDamage { amount: DAMAGE })
        .map_err(|e| e.to_string())?;
    body.tick(TICKS).map_err(|e| e.to_string())?;

    let fixture_path = data.join("fixtures/mint_tick_golden.json");

    if write_golden {
        write_golden_file(
            &fixture_path,
            &profile,
            &body,
            pack.content_version(),
            applied_eat,
        )?;
        println!("wrote {} (eat_applied={applied_eat})", fixture_path.display());
        print_summary(&profile, &body);
        return Ok(());
    }

    if !fixture_path.is_file() {
        return Err(format!(
            "missing golden {}; run with --write-golden first",
            fixture_path.display()
        ));
    }

    let golden: Golden =
        serde_json::from_str(&fs::read_to_string(&fixture_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;

    compare_to_golden(&golden, &profile, &body)?;
    println!("golden match OK");
    print_summary(&profile, &body);
    Ok(())
}

fn write_golden_file(
    path: &Path,
    profile: &Profile,
    body: &BodyState,
    content_version: &str,
    applied_eat: bool,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let golden = Golden {
        schema_version: 1,
        inputs: GoldenInputs {
            era_id: ERA.into(),
            seed: SEED,
            constraints: serde_json::json!({}),
            template_id: TEMPLATE.into(),
            food_id: if applied_eat {
                FOOD.into()
            } else {
                String::new()
            },
            take_damage_amount: DAMAGE,
            tick_count: TICKS,
            content_version: content_version.into(),
        },
        expected: GoldenExpected {
            profile: profile.clone(),
            body_after: BodyAfter {
                channels: body.channels.clone(),
                alive: body.alive,
                tick: body.tick,
            },
        },
        compare: GoldenCompare {
            f64_abs_epsilon: F64_ABS_EPSILON,
            f64_rel_epsilon: 0.0,
        },
    };
    let json = serde_json::to_string_pretty(&golden).map_err(|e| e.to_string())?;
    fs::write(path, json + "\n").map_err(|e| e.to_string())?;
    Ok(())
}

fn compare_to_golden(golden: &Golden, profile: &Profile, body: &BodyState) -> Result<(), String> {
    let eps = golden.compare.f64_abs_epsilon;
    if profile != &golden.expected.profile {
        return Err(format!(
            "profile mismatch:\n got={profile:?}\n exp={:?}",
            golden.expected.profile
        ));
    }
    let exp = &golden.expected.body_after;
    if body.alive != exp.alive || body.tick != exp.tick {
        return Err(format!(
            "alive/tick mismatch: got alive={} tick={} expected alive={} tick={}",
            body.alive, body.tick, exp.alive, exp.tick
        ));
    }
    let c = &body.channels;
    let e = &exp.channels;
    for (name, got, want) in [
        ("health", c.health, e.health),
        ("stamina", c.stamina, e.stamina),
        ("hunger", c.hunger, e.hunger),
        ("thirst", c.thirst, e.thirst),
        ("fatigue", c.fatigue, e.fatigue),
    ] {
        if (got - want).abs() > eps && !f64_eq(got, want) {
            return Err(format!(
                "channel {name}: got {got} expected {want} (eps {eps})"
            ));
        }
    }
    Ok(())
}

fn print_summary(profile: &Profile, body: &BodyState) {
    println!(
        "occupation={} skills={} health={:.4} stamina={:.4} hunger={:.4} thirst={:.4} fatigue={:.4} tick={} alive={}",
        profile.occupation_id,
        profile.skill_ids.len(),
        body.channels.health,
        body.channels.stamina,
        body.channels.hunger,
        body.channels.thirst,
        body.channels.fatigue,
        body.tick,
        body.alive
    );
}

fn find_data_dir() -> Result<PathBuf, String> {
    let candidates = [
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"),
        PathBuf::from("data"),
        PathBuf::from("../data"),
    ];
    for c in candidates {
        if c.join("pack.json").is_file() {
            return Ok(c.canonicalize().unwrap_or(c));
        }
    }
    Err(
        "could not find data/ with pack.json (run from repo root or via cargo run -p mint_and_tick)"
            .into(),
    )
}

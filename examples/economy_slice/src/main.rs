//! Vertical slice: village sample → craft → commission → labor health → era gate.
//!
//! ```bash
//! cargo run -p economy_slice
//! ```

use chronicle_join::{
    craft, economy_health, era_transition_readiness, find_crafters, is_commonly_available,
    CurrencyLedger, RecipePack, ResourcePack, Stockpile, ContextState,
};
use era_skills::{mint, ContentPack, MintConstraints};

fn main() {
    let data = era_skills::workspace_data_dir();
    let pack = ContentPack::load_dir(&data).expect("pack");
    let resources = ResourcePack::load_dir(data.join("resources")).expect("resources");
    let recipes = RecipePack::load_dir(data.join("recipes")).expect("recipes");
    let currency_id = pack.default_currency_id().unwrap_or("currency_token");

    println!("=== chronicle-kit economy slice ===");
    println!(
        "content {} · resources {} · recipes {} · currency {}",
        pack.content_version(),
        resources.len(),
        recipes.len(),
        currency_id
    );

    // Settlement sample
    let mut people = Vec::new();
    for (i, job) in [
        "job_plant_selector",
        "job_plant_selector",
        "job_herd_follower",
        "job_village_potter",
        "job_shelter_builder",
        "job_land_steward_generalist",
        "job_crop_experimenter",
        "job_clay_hearth_generalist",
        "job_tuber_and_root_specialist",
        "job_plant_selector",
    ]
    .iter()
    .enumerate()
    {
        people.push(
            mint(
                &pack,
                "NEO",
                100 + i as u64,
                &MintConstraints {
                    occupation_id: Some((*job).into()),
                    ..Default::default()
                },
            )
            .expect("mint"),
        );
    }
    let blank = mint(
        &pack,
        "NEO",
        200,
        &MintConstraints {
            unassigned: true,
            ..Default::default()
        },
    )
    .expect("blank");
    people.push(blank);

    let refs: Vec<_> = people.iter().collect();
    let health = economy_health(&pack, "NEO", &refs);
    println!(
        "\n[labor] NEO economy_health ok={} gaps={:?}",
        health.ok, health.gaps
    );

    // Stocks + currency
    let mut settlement = Stockpile::new();
    settlement.add("res_clay", 10);
    settlement.add("res_timber", 10);
    settlement.add("res_grain", 20);
    let mut purse = CurrencyLedger::new();
    purse.credit(currency_id, 50);

    // Craft pottery (potter)
    let potter = people
        .iter()
        .find(|p| p.occupation_id == "job_village_potter")
        .expect("potter");
    let recipe = recipes.require("recipe_pottery_vessel").expect("recipe");
    match craft(potter, &mut settlement, recipe) {
        Ok((item, n)) => println!("\n[craft] {} made {} x{}", potter.occupation_id, item, n),
        Err(e) => println!("\n[craft] failed: {e}"),
    }

    // Commission: blank wants pottery — find crafter
    let ranked = find_crafters(&refs, recipe);
    println!("[commission] crafters for pottery: {ranked:?}");

    // Context common goods
    let mut ctx = ContextState::new("demo_village");
    ctx.tech_flags.insert("tech_open_firing_pottery".into());
    ctx.tech_flags.insert("tech_early_agriculture".into());
    println!(
        "[common] pottery_vessel? {}",
        is_commonly_available(&ctx, &recipes, "pottery_vessel")
    );

    // Era transition gate
    let gate = era_transition_readiness(&pack, "NEO", &refs, &ctx, Some(&settlement));
    println!(
        "\n[transition] NEO→ next ready={} gaps={:?}",
        gate.ok, gate.gaps
    );

    println!("\nsettlement stocks: {:?}", settlement.amounts);
    println!("currency: {}={}", currency_id, purse.get(currency_id));
    println!("=== done ===");
}

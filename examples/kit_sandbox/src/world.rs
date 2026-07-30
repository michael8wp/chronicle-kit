//! Host-owned world state wiring chronicle-kit packs to example controls.

use chronicle_join::{
    apply_defense_to_cohesion, apply_density_multipliers, apply_stock_losses,
    archive_institution_for_era, assess_community_defense, audit_biome_economy, balance_ecosystem,
    can_access_archive, can_craft, can_inscribe, can_study_document, can_use, civil_date,
    collect_community_ids, deposit_document, forge_skill_document, inspect_document,
    community_presence_summary, craft, defense_cohesion_multiplier, derive_community_context,
    economy_health, ecosystem_summary, empire_influence, era_has_library,
    era_transition_readiness, export_world_snapshot, find_crafters, format_civil_date,
    pack_snapshot_extensions, SnapshotExtensionsV1,
    harvest_yields, holdings_at_least, inscribe_skill, levy_resources, levy_season_scale,
    influence_intensity_for_era, mint_background_with_influence, occupation_influence_weights,
    withdraw_document, INFLUENCE_INTENSITY_BASE,
    list_community_holdings, load_world_snapshot_json, may_engage_species, primary_community_id,
    rank_seat_candidates, rank_seat_seek_targets, resolve_community_defense, resolve_food,
    reward_help, scale_yields_for_hunt, season_factors_at, seasonal_richness, seed_stocks_for_biomes,
    spawn, species_threat, study_document, subject_id_from_profile, suggest_next_standing_goal,
    suggested_levy_from_private, tick_at_absolute_day, ticks_to_next_season, transfer_tribute,
    use_requirement_for_item, will_deploy_defense, will_mentor, world_snapshot_to_json,
    AnimalDensities, AnimalPack, BodyTemplatePack, CalendarConfig, CommunityCohesion,
    CommunityDensityConfig, ContextState, CurrencyLedger, DefenseInput, deposit_crafted,
    EcosystemInput, ExecutiveSeat, FoodPack, HoldingTier, InventoryBag, InventoryProvenance,
    ItemClassPack, KnowledgeArchive, levy_items, MultiClimate, PlaceGraph, RecipePack,
    RecordMedium, ResourcePack, SnapshotActor, SnapshotAuthority, SocialConfig, SocialMode,
    SpawnConfig, Standing, StandingBook, StandingScope, Stockpile, transfer_items, TreasuryMap,
    UseOutcome, ContractBook, ContractParty, ContractTerm, PartyAssets, PartyKind, ConflictBook,
    ConflictKind, ConflictParty, report_incident, report_contract_breach, severity_from_damage,
};
use vital_graph::Action;
use desktop_combat_host::{
    combat_skill_mods, map_desktop_attack, resolve_strike, DesktopAttackIntent, DesktopAttackKind,
    DesktopCombatState, DesktopTargetContext, ArmorFeelPack, WeaponFeelPack,
};
use era_skills::{
    advance_occupation, atrophy_unused_skills, enter_apprentice, export_passport,
    import_passport, learn_from_mentor_pass, learn_skill, mint_arrival, mint_background,
    mint_background_weighted, practice_skill, record_skill_use, tech_skill_path, AtrophyConfig,
    ContentPack, GrowthConfig, LearnConfig, MintConstraints, Profile,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use vital_graph::BodyState;
use xr_combat_host::load_feel_packs;

/// Host-side errors.
#[derive(Debug, thiserror::Error)]
pub enum WorldError {
    /// Load / command failure.
    #[error("{0}")]
    Msg(String),
}

impl From<String> for WorldError {
    fn from(s: String) -> Self {
        Self::Msg(s)
    }
}

impl From<&str> for WorldError {
    fn from(s: &str) -> Self {
        Self::Msg(s.into())
    }
}

/// Who/what a swing hits.
#[derive(Debug, Clone)]
pub enum SwingTarget {
    /// Another actor index.
    Actor(usize),
    /// Animal species id.
    Animal(String),
}

/// One controllable or NPC actor in the sandbox.
#[derive(Debug, Clone)]
pub struct Actor {
    /// Short label (`you`, `hunter_0`, …).
    pub label: String,
    /// Kit identity.
    pub profile: Profile,
    /// Continuous body.
    pub body: BodyState,
    /// Desktop combat input state (equip + swing tracking).
    pub combat: DesktopCombatState,
    /// Whether this actor is the focused PC.
    pub is_player: bool,
    /// Optional shield class when blocking.
    pub shield_class_id: Option<String>,
    /// Worn armor class ids.
    pub armor_class_ids: Vec<String>,
    /// Portable item bag (class stacks + provenance).
    pub bag: InventoryBag,
}

/// Full sandbox session: kit packs + host controls + world sim knobs.
pub struct HostWorld {
    /// Data root.
    pub data_root: PathBuf,
    /// Content pack.
    pub pack: ContentPack,
    /// Body templates.
    pub templates: BodyTemplatePack,
    /// Foods.
    pub foods: FoodPack,
    /// Item classes.
    pub items: ItemClassPack,
    /// Animals.
    pub animals: AnimalPack,
    /// Resources.
    pub resources: ResourcePack,
    /// Recipes.
    pub recipes: RecipePack,
    /// Weapon feel (shared with XR example).
    pub weapons: WeaponFeelPack,
    /// Armor feel.
    pub armor: ArmorFeelPack,
    /// Actors (index 0 is usually the player when present).
    pub actors: Vec<Actor>,
    /// Focused actor index.
    pub focus: usize,
    /// Community id for residency / climate.
    pub community_id: String,
    /// Biome tags for ecosystem.
    pub biome_tags: Vec<String>,
    /// Last ecosystem densities.
    pub densities: AnimalDensities,
    /// Settlement stockpile.
    pub stocks: Stockpile,
    /// Currency ledger.
    pub ledger: CurrencyLedger,
    /// Derived local climate (rebuilt on demand).
    pub climate: ContextState,
    /// World tick counter (host clock).
    pub tick: u64,
    /// Growth config.
    pub growth: GrowthConfig,
    /// Learn config.
    pub learn: LearnConfig,
    /// Atrophy config.
    pub atrophy: AtrophyConfig,
    /// Community density rules for climate derive.
    pub density: CommunityDensityConfig,
    /// Active era lens for climate / economy reports.
    pub era_id: String,
    /// Event log (newest last).
    pub log: Vec<String>,
    /// Next mint seed counter.
    pub next_seed: u64,
    /// Default currency id from pack.
    pub currency_id: String,
    /// Skill documents (scrolls / tablets / books) for relearning after atrophy.
    pub archive: KnowledgeArchive,
    /// Monotonic doc id counter.
    pub next_doc: u64,
    /// Optional social friction (Off = competence-only + free residency).
    pub social: SocialConfig,
    /// Standing book (ignored when social Off).
    pub standings: StandingBook,
    /// Place cohesion for `community_id`.
    pub cohesion: CommunityCohesion,
    /// Per-community climates (dual-resident / multi-settlement).
    pub climates: MultiClimate,
    /// Per-community treasuries (tax/tribute). Private craft pool remains `stocks`.
    pub treasuries: TreasuryMap,
    /// Civil calendar + seasonal sim (tick is authority).
    pub calendar: CalendarConfig,
    /// Authority-local place graph (`place_id` ≡ community_id).
    pub places: PlaceGraph,
    /// Open/closed contracts (debt, delivery, tribute).
    pub contracts: ContractBook,
    /// People-conflict incidents + feuds (host-reported).
    pub conflicts: ConflictBook,
}

impl HostWorld {
    /// Load all packs from workspace `data/` and XR feel data.
    pub fn load(data_root: impl AsRef<Path>) -> Result<Self, WorldError> {
        let data_root = data_root.as_ref().to_path_buf();
        let pack = ContentPack::load_dir(&data_root).map_err(|e| e.to_string())?;
        let templates = BodyTemplatePack::load_dir(data_root.join("body_templates"))
            .map_err(|e| e.to_string())?;
        let foods = FoodPack::load_dir(data_root.join("foods")).map_err(|e| e.to_string())?;
        let items = ItemClassPack::load_dir(data_root.join("items")).map_err(|e| e.to_string())?;
        let animals =
            AnimalPack::load_dir(data_root.join("animals")).map_err(|e| e.to_string())?;
        let resources =
            ResourcePack::load_dir(data_root.join("resources")).map_err(|e| e.to_string())?;
        let recipes =
            RecipePack::load_dir(data_root.join("recipes")).map_err(|e| e.to_string())?;
        let (weapons, armor) =
            load_feel_packs(xr_combat_host::example_data_dir()).map_err(|e| e.to_string())?;

        let currency_id = pack
            .default_currency_id()
            .unwrap_or("currency_token")
            .to_string();
        let mut ledger = CurrencyLedger::new();
        ledger.credit(&currency_id, 0);

        let mut world = Self {
            data_root,
            pack,
            templates,
            foods,
            items,
            animals,
            resources,
            recipes,
            weapons,
            armor,
            actors: Vec::new(),
            focus: 0,
            community_id: "sandbox_village".into(),
            biome_tags: vec!["woodland".into(), "grassy_plain".into()],
            densities: BTreeMap::new(),
            stocks: Stockpile::new(),
            ledger,
            climate: ContextState::new("sandbox_climate"),
            tick: 0,
            growth: GrowthConfig::default(),
            learn: LearnConfig::default(),
            atrophy: AtrophyConfig::default(),
            density: CommunityDensityConfig::default(),
            era_id: "NEO".into(),
            log: vec![
                "kit_sandbox — integrated host for chronicle-kit development".into(),
                "type `help` · `coverage` · `mint demo`".into(),
            ],
            next_seed: 1000,
            currency_id,
            archive: KnowledgeArchive::new("NEO"),
            next_doc: 1,
            social: SocialConfig::default(), // Off until `social on`
            standings: StandingBook::new(),
            cohesion: CommunityCohesion::ideal("sandbox_village"),
            climates: MultiClimate::default(),
            treasuries: TreasuryMap::default(),
            calendar: CalendarConfig::standard(),
            places: PlaceGraph::sandbox_demo(),
            contracts: ContractBook::new(),
            conflicts: ConflictBook::new(),
        };
        // Active place biomes from graph node
        if let Some(node) = world.places.places.get(&world.community_id) {
            world.biome_tags = node.biome_tags.clone();
        }
        world.rebalance_ecosystem();
        world.rederive_climate();
        Ok(world)
    }

    fn conflict_party_label(&self, p: &ConflictParty) -> String {
        match p.kind {
            chronicle_join::ConflictPartyKind::Actor => {
                if let Some((i, a)) = self
                    .actors
                    .iter()
                    .enumerate()
                    .find(|(_, a)| subject_id_from_profile(&a.profile) == p.id)
                {
                    format!("actor[{i}]={}", a.label)
                } else {
                    format!("actor:{}", p.id)
                }
            }
            chronicle_join::ConflictPartyKind::Community => format!("community:{}", p.id),
        }
    }

    /// Incidents + open feuds.
    pub fn conflicts_report(&self) -> String {
        let mut lines = vec![format!(
            "conflicts: {} incidents, {} feuds (open={})",
            self.conflicts.incidents.len(),
            self.conflicts.feuds.len(),
            self.conflicts.feuds.values().filter(|f| f.open).count()
        )];
        for i in self.conflicts.incidents.values().rev().take(12) {
            lines.push(format!(
                "  {} {:?} sev={:.2} {} → {} @{} t={}",
                i.id,
                i.kind,
                i.severity,
                self.conflict_party_label(&i.actor),
                self.conflict_party_label(&i.target),
                i.place_id.as_deref().unwrap_or("?"),
                i.tick
            ));
        }
        for f in self.conflicts.feuds.values().filter(|f| f.open) {
            lines.push(format!(
                "  feud {} heat={:.2} {} ↔ {}",
                f.id,
                f.heat,
                self.conflict_party_label(&f.a),
                self.conflict_party_label(&f.b)
            ));
        }
        if self.conflicts.incidents.is_empty() && self.conflicts.feuds.is_empty() {
            lines.push("  (none — report after host combat / theft / breach)".into());
        }
        lines.join("\n")
    }

    /// Report people-conflict incident (focus → target actor or community).
    pub fn conflict_report(
        &mut self,
        kind: ConflictKind,
        target: &str,
        severity: Option<f64>,
    ) -> Result<String, WorldError> {
        let focus = self.focused()?;
        let actor = ConflictParty::actor(subject_id_from_profile(&focus.profile));
        let target_party = if target == "town" || target == "treasury" || target == "community" {
            ConflictParty::community(&self.community_id)
        } else {
            let idx: usize = target
                .parse()
                .map_err(|_| "target = actor idx or town")?;
            let t = self
                .actors
                .get(idx)
                .ok_or_else(|| format!("no actor[{idx}]"))?;
            ConflictParty::actor(subject_id_from_profile(&t.profile))
        };
        let place = self.community_id.clone();
        let tick = self.tick;
        let fallout = {
            let social = self.social.clone();
            report_incident(
                &mut self.conflicts,
                &social,
                &mut self.standings,
                Some(&mut self.cohesion),
                kind,
                actor,
                target_party,
                Some(place),
                tick,
                severity,
                None,
            )
            .map_err(|e| e.to_string())?
        };
        Ok(format!(
            "incident {} {:?} feud={:?} social={} standing_c={:?} cohesion={:?}",
            fallout.incident_id,
            kind,
            fallout.feud_id,
            fallout.social_applied,
            fallout.community_standing,
            fallout.cohesion
        ))
    }

    /// After host strike damage: record harm incident.
    pub fn conflict_from_damage(
        &mut self,
        target_idx: usize,
        damage: f64,
    ) -> Result<String, WorldError> {
        self.conflict_report(
            ConflictKind::Harm,
            &target_idx.to_string(),
            Some(severity_from_damage(damage)),
        )
    }

    /// Breach contract + people-conflict incident (when social/conflict tracking desired).
    pub fn contract_breach_with_conflict(&mut self, id: &str) -> Result<String, WorldError> {
        let (ob, oe, place) = {
            let c = self.contracts.get(id).map_err(|e| e.to_string())?;
            (
                c.obligor.clone(),
                c.obligee.clone(),
                c.place_id.clone(),
            )
        };
        let msg = self.contract_breach(id)?;
        let actor = match ob.kind {
            PartyKind::Actor => ConflictParty::actor(ob.id),
            PartyKind::Community => ConflictParty::community(ob.id),
        };
        let target = match oe.kind {
            PartyKind::Actor => ConflictParty::actor(oe.id),
            PartyKind::Community => ConflictParty::community(oe.id),
        };
        let tick = self.tick;
        let social = self.social.clone();
        let fallout = report_contract_breach(
            &mut self.conflicts,
            &social,
            &mut self.standings,
            Some(&mut self.cohesion),
            actor,
            target,
            place.or_else(|| Some(self.community_id.clone())),
            tick,
            id,
        )
        .map_err(|e| e.to_string())?;
        Ok(format!(
            "{msg}; conflict {} feud={:?}",
            fallout.incident_id, fallout.feud_id
        ))
    }

    /// Cool/close feud.
    pub fn feud_cool(&mut self, feud_id: &str, close: bool) -> Result<String, WorldError> {
        let f = self
            .conflicts
            .cool_feud(feud_id, self.tick, close)
            .map_err(|e| e.to_string())?;
        Ok(format!(
            "feud {} open={} heat={:.2}",
            f.id, f.open, f.heat
        ))
    }

    fn party_label(&self, p: &ContractParty) -> String {
        match p.kind {
            PartyKind::Actor => {
                if let Some((i, a)) = self
                    .actors
                    .iter()
                    .enumerate()
                    .find(|(_, a)| subject_id_from_profile(&a.profile) == p.id)
                {
                    format!("actor[{i}]={}", a.label)
                } else {
                    format!("actor:{}", p.id)
                }
            }
            PartyKind::Community => format!("community:{}", p.id),
        }
    }

    /// List contracts (open first).
    pub fn contracts_report(&self) -> String {
        if self.contracts.by_id.is_empty() {
            return "contracts: (none)".into();
        }
        let mut lines = vec![format!(
            "contracts: {} total, {} open, overdue={}",
            self.contracts.by_id.len(),
            self.contracts.open_ids().len(),
            self.contracts.overdue(self.tick).len()
        )];
        for c in self.contracts.by_id.values() {
            let due = c
                .due_tick
                .map(|d| format!(" due={d}"))
                .unwrap_or_default();
            let od = if c.is_overdue(self.tick) {
                " OVERDUE"
            } else {
                ""
            };
            lines.push(format!(
                "  {} {:?} {:?}  {} → {}  terms={}{due}{od}",
                c.id,
                c.kind,
                c.state,
                self.party_label(&c.obligor),
                self.party_label(&c.obligee),
                c.terms.len()
            ));
        }
        lines.join("\n")
    }

    /// Open debt: focus actor owes currency to active community treasury.
    pub fn contract_open_debt(&mut self, amount: u64, due_in: Option<u64>) -> Result<String, WorldError> {
        let a = self.focused()?;
        let obligor = ContractParty::actor(subject_id_from_profile(&a.profile));
        let place = self.community_id.clone();
        let obligee = ContractParty::community(&place);
        let due = due_in.map(|d| self.tick.saturating_add(d));
        let c = self
            .contracts
            .open_debt(
                obligor,
                obligee,
                vec![ContractTerm::currency(&self.currency_id, amount)],
                self.tick,
                due,
                Some(place),
            )
            .map_err(|e| e.to_string())?;
        Ok(format!(
            "opened {} debt {}×{} due={:?} (focus → treasury)",
            c.id, amount, self.currency_id, c.due_tick
        ))
    }

    /// Open delivery: focus delivers items to another actor or to treasury (`to` = idx or `treasury`).
    pub fn contract_open_delivery(
        &mut self,
        item_class_id: &str,
        qty: u64,
        to: &str,
        due_in: Option<u64>,
        recipe_id: Option<&str>,
    ) -> Result<String, WorldError> {
        let a = self.focused()?;
        let obligor = ContractParty::actor(subject_id_from_profile(&a.profile));
        let obligee = if to == "treasury" || to == "town" {
            ContractParty::community(&self.community_id)
        } else {
            let idx: usize = to.parse().map_err(|_| "to = actor idx or treasury")?;
            let b = self
                .actors
                .get(idx)
                .ok_or_else(|| format!("no actor[{idx}]"))?;
            ContractParty::actor(subject_id_from_profile(&b.profile))
        };
        let due = due_in.map(|d| self.tick.saturating_add(d));
        let place = self.community_id.clone();
        let c = self
            .contracts
            .open_delivery(
                obligor,
                obligee,
                vec![ContractTerm::item(item_class_id, qty)],
                self.tick,
                due,
                Some(place),
                recipe_id.map(|s| s.into()),
            )
            .map_err(|e| e.to_string())?;
        Ok(format!(
            "opened {} delivery {qty}×{item_class_id} → {to} due={:?}",
            c.id, c.due_tick
        ))
    }

    /// Open tribute: private stocks → community treasury (resource).
    pub fn contract_open_tribute(
        &mut self,
        resource_id: &str,
        amount: u64,
        due_in: Option<u64>,
    ) -> Result<String, WorldError> {
        let place = self.community_id.clone();
        // Sandbox: "person" stocks = private stockpile party as community self→treasury is wrong.
        // Model as actor (focus) owing community resource from private stocks via party assets binding.
        let a = self.focused()?;
        let obligor = ContractParty::actor(subject_id_from_profile(&a.profile));
        let obligee = ContractParty::community(&place);
        let due = due_in.map(|d| self.tick.saturating_add(d));
        let c = self
            .contracts
            .open_tribute(
                obligor,
                obligee,
                vec![ContractTerm::resource(resource_id, amount)],
                self.tick,
                due,
                Some(place),
            )
            .map_err(|e| e.to_string())?;
        Ok(format!(
            "opened {} tribute {amount}×{resource_id} due={:?}",
            c.id, c.due_tick
        ))
    }

    /// Fulfill contract by id (moves assets for known party bindings).
    pub fn contract_fulfill(&mut self, id: &str) -> Result<String, WorldError> {
        let tick = self.tick;
        let (ob, oe, terms) = {
            let c = self.contracts.get(id).map_err(|e| e.to_string())?;
            if !c.is_open() {
                return Err(format!("contract {id} not open").into());
            }
            (c.obligor.clone(), c.obligee.clone(), c.terms.clone())
        };

        // Bind assets: Actor → bag (+ private stocks/ledger for resource/currency);
        // Community → treasury.
        // Currency/resource for actors use world ledger / private stocks (household).
        let need_currency = terms
            .iter()
            .any(|t| matches!(t, ContractTerm::Currency { .. }));
        let need_res = terms
            .iter()
            .any(|t| matches!(t, ContractTerm::Resource { .. }));
        let need_item = terms
            .iter()
            .any(|t| matches!(t, ContractTerm::Item { .. }));

        // Ensure treasury exists for community parties
        for p in [&ob, &oe] {
            if p.kind == PartyKind::Community {
                let _ = self.treasuries.get_or_create(&p.id);
            }
        }

        // Actor index helper
        let actor_idx = |party: &ContractParty| -> Result<Option<usize>, WorldError> {
            if party.kind != PartyKind::Actor {
                return Ok(None);
            }
            self.actors
                .iter()
                .position(|a| subject_id_from_profile(&a.profile) == party.id)
                .map(Some)
                .ok_or_else(|| format!("unknown actor party {}", party.id).into())
        };
        let oi = actor_idx(&ob)?;
        let ei = actor_idx(&oe)?;

        // Safety: if both actors and need items, use split bags via take
        if need_item && oi.is_some() && ei.is_some() {
            let oi = oi.unwrap();
            let ei = ei.unwrap();
            if oi == ei {
                return Err("obligor and obligee same actor".into());
            }
            let mut from_bag = std::mem::take(&mut self.actors[oi].bag);
            let mut to_bag = std::mem::take(&mut self.actors[ei].bag);
            let mut from = PartyAssets {
                stocks: if need_res {
                    Some(&mut self.stocks)
                } else {
                    None
                },
                bag: Some(&mut from_bag),
                ledger: if need_currency {
                    Some(&mut self.ledger)
                } else {
                    None
                },
            };
            // obligee actor: items only on bag; currency/res still go to world ledger/stocks if mixed — rare
            let mut to = PartyAssets {
                stocks: None,
                bag: Some(&mut to_bag),
                ledger: None,
            };
            let r = self
                .contracts
                .fulfill(id, tick, &mut from, &mut to)
                .map_err(|e| e.to_string());
            self.actors[oi].bag = from_bag;
            self.actors[ei].bag = to_bag;
            r?;
            return Ok(format!("fulfilled {id} (actor→actor items)"));
        }

        // General path with sequential mutable access via takes
        let mut from_bag_store = oi.map(|i| std::mem::take(&mut self.actors[i].bag));
        let mut to_bag_store = ei.map(|i| std::mem::take(&mut self.actors[i].bag));

        // Community bags: take from treasury
        let mut from_t_bag = if ob.kind == PartyKind::Community {
            self.treasuries
                .by_id
                .get_mut(&ob.id)
                .map(|t| std::mem::take(&mut t.bag))
        } else {
            None
        };
        let mut to_t_bag = if oe.kind == PartyKind::Community {
            self.treasuries
                .by_id
                .get_mut(&oe.id)
                .map(|t| std::mem::take(&mut t.bag))
        } else {
            None
        };
        let mut from_t_stocks = if ob.kind == PartyKind::Community {
            self.treasuries
                .by_id
                .get_mut(&ob.id)
                .map(|t| std::mem::take(&mut t.stocks))
        } else {
            None
        };
        let mut to_t_stocks = if oe.kind == PartyKind::Community {
            self.treasuries
                .by_id
                .get_mut(&oe.id)
                .map(|t| std::mem::take(&mut t.stocks))
        } else {
            None
        };
        let mut from_t_led = if ob.kind == PartyKind::Community {
            self.treasuries
                .by_id
                .get_mut(&ob.id)
                .map(|t| std::mem::take(&mut t.ledger))
        } else {
            None
        };
        let mut to_t_led = if oe.kind == PartyKind::Community {
            self.treasuries
                .by_id
                .get_mut(&oe.id)
                .map(|t| std::mem::take(&mut t.ledger))
        } else {
            None
        };

        // Actor obligor uses private stocks/world ledger for res/currency
        let use_world_stocks_from = ob.kind == PartyKind::Actor && need_res;
        let use_world_led_from = ob.kind == PartyKind::Actor && need_currency;
        let mut world_stocks = if use_world_stocks_from {
            Some(std::mem::take(&mut self.stocks))
        } else {
            None
        };
        let mut world_led = if use_world_led_from {
            Some(std::mem::take(&mut self.ledger))
        } else {
            None
        };

        let r = {
            let mut from = PartyAssets {
                stocks: if use_world_stocks_from {
                    world_stocks.as_mut()
                } else {
                    from_t_stocks.as_mut()
                },
                bag: from_bag_store
                    .as_mut()
                    .or(from_t_bag.as_mut()),
                ledger: if use_world_led_from {
                    world_led.as_mut()
                } else {
                    from_t_led.as_mut()
                },
            };
            let mut to = PartyAssets {
                stocks: to_t_stocks.as_mut(),
                bag: to_bag_store.as_mut().or(to_t_bag.as_mut()),
                ledger: to_t_led.as_mut(),
            };
            self.contracts
                .fulfill(id, tick, &mut from, &mut to)
                .map_err(|e| e.to_string())
        };

        // restore
        if let Some(s) = world_stocks {
            self.stocks = s;
        }
        if let Some(l) = world_led {
            self.ledger = l;
        }
        if let Some(i) = oi {
            if let Some(b) = from_bag_store.take() {
                self.actors[i].bag = b;
            }
        }
        if let Some(i) = ei {
            if let Some(b) = to_bag_store.take() {
                self.actors[i].bag = b;
            }
        }
        if ob.kind == PartyKind::Community {
            if let Some(t) = self.treasuries.by_id.get_mut(&ob.id) {
                if let Some(b) = from_t_bag.take() {
                    t.bag = b;
                }
                if let Some(s) = from_t_stocks.take() {
                    t.stocks = s;
                }
                if let Some(l) = from_t_led.take() {
                    t.ledger = l;
                }
            }
        }
        if oe.kind == PartyKind::Community {
            if let Some(t) = self.treasuries.by_id.get_mut(&oe.id) {
                if let Some(b) = to_t_bag.take() {
                    t.bag = b;
                }
                if let Some(s) = to_t_stocks.take() {
                    t.stocks = s;
                }
                if let Some(l) = to_t_led.take() {
                    t.ledger = l;
                }
            }
        }

        r?;
        Ok(format!("fulfilled {id}"))
    }

    /// Breach contract.
    pub fn contract_breach(&mut self, id: &str) -> Result<String, WorldError> {
        let c = self
            .contracts
            .breach(id, self.tick)
            .map_err(|e| e.to_string())?;
        Ok(format!("breached {} ({:?})", c.id, c.kind))
    }

    /// Cancel contract.
    pub fn contract_cancel(&mut self, id: &str) -> Result<String, WorldError> {
        let c = self
            .contracts
            .cancel(id, self.tick)
            .map_err(|e| e.to_string())?;
        Ok(format!("cancelled {}", c.id))
    }

    /// Place graph summary + active place.
    pub fn places_report(&self) -> String {
        let mut lines = vec![format!("active place = {}", self.community_id)];
        lines.extend(self.places.summary_lines());
        let pool = self.places.spawn_pool();
        if !pool.is_empty() {
            lines.push(format!("spawn_pool: {pool:?}"));
        }
        lines.join("\n")
    }

    /// Shortest path between two places (default: active → dest).
    pub fn path_report(&self, from: Option<&str>, to: &str) -> Result<String, WorldError> {
        let from = from.unwrap_or(self.community_id.as_str());
        let p = self
            .places
            .path_cost(from, to)
            .map_err(|e| e.to_string())?;
        Ok(format!(
            "path {} → {} = {} ticks via {:?}",
            from, to, p.total_ticks, p.places
        ))
    }

    /// Move active community to a known place (host travel). Advances world tick by path cost.
    pub fn go_place(&mut self, place_id: &str) -> Result<String, WorldError> {
        let from = self.community_id.clone();
        if from == place_id {
            return Ok(format!("already at {place_id}"));
        }
        let path = self
            .places
            .path_cost(&from, place_id)
            .map_err(|e| e.to_string())?;
        let cost = path.total_ticks;
        if cost > 0 {
            self.tick = self.tick.saturating_add(cost);
            for a in &mut self.actors {
                let _ = a.body.tick(cost);
            }
        }
        self.community_id = place_id.into();
        if let Some(node) = self.places.places.get(place_id) {
            self.biome_tags = node.biome_tags.clone();
        }
        self.cohesion.community_id = place_id.into();
        self.rebalance_ecosystem();
        self.rederive_climate();
        Ok(format!(
            "traveled {} → {} in {} ticks via {:?}; biomes={:?}",
            from, place_id, cost, path.places, self.biome_tags
        ))
    }

    /// Current season factors at world tick.
    pub fn season_now(&self) -> chronicle_join::SeasonFactors {
        season_factors_at(self.tick, &self.calendar)
    }

    /// Civil date report (year / season / day + factors + festivals).
    pub fn date_report(&self) -> String {
        let date = civil_date(self.tick, &self.calendar);
        let factors = season_factors_at(self.tick, &self.calendar);
        let mut lines = vec![
            format_civil_date(&date, &factors),
            format!(
                "factors crop={:.2} hunt={:.2} campaign={:.2} forage={:.2} lean={}",
                factors.crop, factors.hunt, factors.campaign, factors.forage, factors.lean
            ),
            format!(
                "ticks/day={} days/season={} year_ticks={} next_season_in={}",
                self.calendar.ticks_per_day,
                self.calendar.days_per_season,
                self.calendar.ticks_per_year(),
                ticks_to_next_season(self.tick, &self.calendar)
            ),
        ];
        if let Some(ep) = &self.calendar.epoch_label {
            lines.push(format!("epoch: {ep}"));
        }
        lines.join("\n")
    }

    /// Jump world tick to start of absolute day (0-based) — body not rewound.
    pub fn set_day(&mut self, absolute_day: u64) -> String {
        self.tick = tick_at_absolute_day(absolute_day, &self.calendar);
        self.rebalance_ecosystem();
        format!("tick={} · {}", self.tick, self.date_report().lines().next().unwrap_or(""))
    }

    /// Advance one full season (or `n` seasons).
    pub fn advance_season(&mut self, n: u64) -> String {
        let n = n.max(1);
        let step = self.calendar.ticks_per_season().saturating_mul(n);
        self.tick = self.tick.saturating_add(step);
        for a in &mut self.actors {
            let _ = a.body.tick(step);
        }
        self.rebalance_ecosystem();
        format!("+{n} season(s) · {}", self.date_report().lines().next().unwrap_or(""))
    }

    /// Append log line.
    pub fn push_log(&mut self, s: impl Into<String>) {
        self.log.push(s.into());
        if self.log.len() > 200 {
            self.log.drain(0..self.log.len() - 200);
        }
    }

    fn alloc_seed(&mut self) -> u64 {
        let s = self.next_seed;
        self.next_seed += 1;
        s
    }

    /// Focused actor mut.
    pub fn focused_mut(&mut self) -> Result<&mut Actor, WorldError> {
        self.actors
            .get_mut(self.focus)
            .ok_or_else(|| "no actors — use `mint arrival` or `mint job <id>`".into())
    }

    /// Focused actor.
    pub fn focused(&self) -> Result<&Actor, WorldError> {
        self.actors
            .get(self.focus)
            .ok_or_else(|| "no actors — use `mint arrival` or `mint job <id>`".into())
    }

    fn push_actor(
        &mut self,
        label: String,
        profile: Profile,
        is_player: bool,
    ) -> Result<usize, WorldError> {
        let spawned = spawn(
            &self.templates,
            &profile,
            &SpawnConfig {
                template_id: "humanoid_default".into(),
                vital_seed: Some(profile.seed),
            },
        )
        .map_err(|e| e.to_string())?;
        let combat = DesktopCombatState::new("stone_knife");
        let idx = self.actors.len();
        self.actors.push(Actor {
            label,
            profile: spawned.profile,
            body: spawned.body,
            combat,
            is_player,
            shield_class_id: None,
            armor_class_ids: Vec::new(),
            bag: InventoryBag::new(),
        });
        if is_player || self.actors.len() == 1 {
            self.focus = idx;
        }
        Ok(idx)
    }

    /// Mint unemployed PC arrival.
    pub fn mint_arrival_pc(&mut self, era: &str) -> Result<String, WorldError> {
        let seed = self.alloc_seed();
        let tick = self.tick;
        let cid = self.community_id.clone();
        let mut profile = mint_arrival(&self.pack, era, seed).map_err(|e| e.to_string())?;
        profile.enter_as_traveler(&cid, Some(tick));
        let label = format!("you_{seed}");
        let idx = self.push_actor(label.clone(), profile, true)?;
        self.rederive_climate();
        self.push_log(format!(
            "minted arrival {label} era={era} (traveler in {cid})"
        ));
        Ok(format!("actor[{idx}] {label} unassigned traveler"))
    }

    /// Mint background NPC with occupation.
    pub fn mint_job_npc(&mut self, era: &str, occupation_id: &str) -> Result<String, WorldError> {
        let seed = self.alloc_seed();
        let tick = self.tick;
        let cid = self.community_id.clone();
        let mut profile = mint_background(
            &self.pack,
            era,
            seed,
            &MintConstraints {
                occupation_id: Some(occupation_id.into()),
                ..Default::default()
            },
        )
        .map_err(|e| e.to_string())?;
        profile.become_resident(&cid, Some(tick));
        let label = format!("{occupation_id}_{seed}");
        let idx = self.push_actor(label.clone(), profile, false)?;
        self.rebalance_ecosystem();
        self.rederive_climate();
        self.push_log(format!("minted resident NPC {label}"));
        Ok(format!("actor[{idx}] {label} resident"))
    }

    /// Equip kit weapon class on focused actor (must have feel binding).
    pub fn equip(&mut self, item_class_id: &str) -> Result<String, WorldError> {
        if self.weapons.get(item_class_id).is_none() {
            let known: Vec<_> = self
                .weapons
                .iter()
                .map(|w| w.item_class_id.as_str())
                .collect();
            return Err(format!(
                "no weapon feel for `{item_class_id}` — known: {}",
                known.join(", ")
            )
            .into());
        }
        let a = self.focused_mut()?;
        a.combat.weapon_class_id = item_class_id.into();
        let msg = format!("{} equipped {item_class_id}", a.label);
        self.push_log(msg.clone());
        Ok(msg)
    }

    /// Wear shield / armor class ids.
    pub fn wear(&mut self, item_class_id: &str) -> Result<String, WorldError> {
        let is_shield = self
            .armor
            .get(item_class_id)
            .map(|a| a.is_shield)
            .unwrap_or_else(|| item_class_id.contains("shield"));
        let a = self.focused_mut()?;
        if is_shield {
            a.shield_class_id = Some(item_class_id.into());
        } else if !a.armor_class_ids.iter().any(|x| x == item_class_id) {
            a.armor_class_ids.push(item_class_id.into());
        }
        let msg = format!("{} wearing {item_class_id}", a.label);
        self.push_log(msg.clone());
        Ok(msg)
    }

    /// Set block held on focused actor.
    pub fn set_block(&mut self, on: bool) -> Result<String, WorldError> {
        let a = self.focused_mut()?;
        a.combat.block_held = on;
        Ok(format!("{} block={on}", a.label))
    }

    /// Continuous strike from desktop intent against actor or animal.
    pub fn swing(
        &mut self,
        kind: DesktopAttackKind,
        target: SwingTarget,
        hit: bool,
    ) -> Result<String, WorldError> {
        let focus = self.focus;
        if self.actors.get(focus).is_none() {
            return Err("no focused actor".into());
        }

        let weapon_id = self.actors[focus].combat.weapon_class_id.clone();
        let w = self
            .weapons
            .get(&weapon_id)
            .ok_or_else(|| format!("no feel for {weapon_id}"))?;
        let mods = combat_skill_mods(&self.actors[focus].profile, w);
        let attacker_label = self.actors[focus].label.clone();
        let config = self.actors[focus].combat.config;

        let intent = DesktopAttackIntent {
            weapon_class_id: weapon_id.clone(),
            kind,
            mouse_speed_px_s: match kind {
                DesktopAttackKind::Light => 400.0,
                DesktopAttackKind::Heavy => 1800.0,
                DesktopAttackKind::Thrust => 900.0,
            },
            hold_duration_s: match kind {
                DesktopAttackKind::Heavy => 0.55,
                _ => 0.08,
            },
            hit_confirmed: hit,
        };

        let (target_ctx, target_desc) = match &target {
            SwingTarget::Actor(i) => {
                let t = self
                    .actors
                    .get(*i)
                    .ok_or_else(|| format!("no actor[{i}]"))?;
                let ctx = DesktopTargetContext {
                    defender_blocking: t.combat.block_held,
                    defender_shield_class_id: t.shield_class_id.clone(),
                    defender_armor_class_ids: t.armor_class_ids.clone(),
                    target_threat: 1.0,
                };
                (ctx, format!("actor[{i}] {}", t.label))
            }
            SwingTarget::Animal(id) => {
                let animal = self.animals.require(id).map_err(|e| e.to_string())?;
                let _ = may_engage_species(&self.actors[focus].profile, animal);
                let ctx = DesktopTargetContext::animal(species_threat(animal));
                (ctx, format!("animal {id} ({})", animal.name))
            }
        };

        let report = map_desktop_attack(&self.weapons, &intent, &config, &target_ctx)
            .ok_or_else(|| "map_desktop_attack failed".to_string())?;
        let result = resolve_strike(&self.weapons, &self.armor, &report, mods);

        for act in &result.attacker_actions {
            let _ = self.actors[focus].body.apply(act);
        }

        let mut kill_note = String::new();
        match target {
            SwingTarget::Actor(i) => {
                if i == focus {
                    return Err("cannot swing at self".into());
                }
                for act in &result.defender_actions {
                    let _ = self.actors[i].body.apply(act);
                }
                if !self.actors[i].body.alive {
                    kill_note = format!("; {} down", self.actors[i].label);
                }
            }
            SwingTarget::Animal(ref id) => {
                let animal = self.animals.require(id).map_err(|e| e.to_string())?;
                let threat = species_threat(animal).max(0.1);
                // Sandbox harvest threshold: strong hit vs threat.
                let fatal = hit && result.damage_dealt >= (18.0 * threat).min(40.0);
                if fatal {
                    let yields = scale_yields_for_hunt(
                        harvest_yields(animal),
                        &season_factors_at(self.tick, &self.calendar),
                    );
                    for (rid, n) in yields {
                        self.stocks.add(&rid, n);
                    }
                    if let Some(skill) = animal
                        .danger
                        .as_ref()
                        .and_then(|d| d.hunt_skill_id.as_ref())
                        .cloned()
                    {
                        let tick = self.tick;
                        let growth = self.growth.clone();
                        let a = &mut self.actors[focus];
                        if a.profile.skill_ids.iter().any(|s| s == &skill) {
                            practice_skill(&mut a.profile, &skill, tick, &growth);
                        } else {
                            record_skill_use(&mut a.profile, &skill, tick);
                        }
                    }
                    if let Some(d) = self.densities.get_mut(id) {
                        *d = (*d * 0.92).max(0.0);
                    }
                    kill_note = format!("; harvested {id}");
                }
            }
        }

        if let Some(skill) = w.recommended_skill_id.as_ref().cloned() {
            let tick = self.tick;
            let a = &mut self.actors[focus];
            if a.profile.skill_ids.iter().any(|s| s == &skill) {
                record_skill_use(&mut a.profile, &skill, tick);
            }
        }

        let msg = format!(
            "{attacker_label} {:?} → {target_desc} dmg={:.2} prep={}{kill_note}",
            kind, result.damage_dealt, mods.prepared
        );
        self.push_log(msg.clone());
        for n in result.notes {
            self.push_log(format!("  · {n}"));
        }
        Ok(msg)
    }

    /// Body tick for all actors.
    pub fn tick_world(&mut self, n: u64) -> Result<String, WorldError> {
        let n = n.max(1);
        for a in &mut self.actors {
            let _ = a.body.tick(n);
        }
        self.tick = self.tick.saturating_add(n);
        self.rebalance_ecosystem();
        Ok(format!("ticked {n}; world_tick={}", self.tick))
    }

    /// Eat from food pack.
    pub fn eat(&mut self, food_id: &str) -> Result<String, WorldError> {
        let action = resolve_food(&self.foods, food_id).map_err(|e| e.to_string())?;
        let a = self.focused_mut()?;
        a.body.apply(&action).map_err(|e| e.to_string())?;
        Ok(format!("{} ate {food_id}", a.label))
    }

    /// Practice skill on focus.
    pub fn practice(&mut self, skill_id: &str) -> Result<String, WorldError> {
        let tick = self.tick;
        let growth = self.growth.clone();
        let a = self.focused_mut()?;
        match practice_skill(&mut a.profile, skill_id, tick, &growth) {
            Some(ev) => Ok(format!("{} practice → {:?}", a.label, ev)),
            None => Ok(format!(
                "{} practiced {skill_id} (no promote / missing skill)",
                a.label
            )),
        }
    }

    /// Learn skill if prereqs met (no mentor).
    pub fn learn(&mut self, skill_id: &str) -> Result<String, WorldError> {
        if self.actors.get(self.focus).is_none() {
            return Err("no actors — use `mint arrival` or `mint job <id>`".into());
        }
        let learn = self.learn.clone();
        let focus = self.focus;
        learn_skill(
            &self.pack,
            &mut self.actors[focus].profile,
            skill_id,
            None,
            &learn,
        )
        .map_err(|e| e.to_string())?;
        let label = self.actors[focus].label.clone();
        self.rederive_climate();
        Ok(format!("{label} learned {skill_id}"))
    }

    /// Settle focused as resident (standing gate when social On).
    pub fn settle(&mut self) -> Result<String, WorldError> {
        let tick = self.tick;
        let cid = self.community_id.clone();
        let social = self.social.clone();
        let focus = self.focus;
        if self.actors.get(focus).is_none() {
            return Err("no actors".into());
        }
        // Split standings borrow from profile mut via temporary check then mutate
        {
            let sid = subject_id_from_profile(&self.actors[focus].profile);
            if !chronicle_join::can_accept_as_resident(&social, &self.standings, &sid, &cid) {
                let have = self
                    .standings
                    .access_of(&sid, &StandingScope::community(&cid))
                    .unwrap_or(0.0);
                return Err(format!(
                    "not accepted as resident: need standing >= {:.2}, have {:.2}",
                    social.resident_standing_threshold, have
                )
                .into());
            }
        }
        self.actors[focus]
            .profile
            .become_resident(&cid, Some(tick));
        let label = self.actors[focus].label.clone();
        self.rebalance_ecosystem();
        self.rederive_climate();
        let mode = if self.social.is_on() { "On" } else { "Off" };
        Ok(format!(
            "{label} is now resident of {cid} (social={mode}; multi-community memberships OK)"
        ))
    }

    /// Enable/disable social module.
    pub fn set_social_mode(&mut self, on: bool) -> String {
        self.social.mode = if on {
            SocialMode::On
        } else {
            SocialMode::Off
        };
        format!(
            "social={:?} (Off → competence-only; primary community via residency)",
            self.social.mode
        )
    }

    /// Show standing / cohesion / primary community for focus.
    pub fn social_status(&self) -> String {
        let a = match self.focused() {
            Ok(x) => x,
            Err(_) => {
                return format!(
                    "social={:?} cohesion={:.2} community={}",
                    self.social.mode,
                    self.cohesion.cohesion_clamped(),
                    self.community_id
                )
            }
        };
        let sid = subject_id_from_profile(&a.profile);
        let access = self
            .standings
            .access_of(&sid, &StandingScope::community(&self.community_id))
            .unwrap_or(if self.social.is_on() { 0.5 } else { 1.0 });
        let primary = primary_community_id(&a.profile).unwrap_or_else(|| "(none)".into());
        let memberships: Vec<_> = a
            .profile
            .community_memberships
            .iter()
            .map(|(id, m)| format!("{id}:{:?}", m.status))
            .collect();
        format!(
            "social={:?} subject={sid} standing@{:.2} thr_resident={:.2}\ncohesion={:.2} free_rider={:.2} fear={:.2}\nprimary_community={primary}\nmemberships={memberships:?}",
            self.social.mode,
            access,
            self.social.resident_standing_threshold,
            self.cohesion.cohesion_clamped(),
            self.cohesion.free_rider_pressure,
            self.cohesion.fear_pressure,
        )
    }

    /// Set community standing for focused (or actor index).
    pub fn standing_set(&mut self, actor_idx: Option<usize>, access: f64) -> Result<String, WorldError> {
        let i = actor_idx.unwrap_or(self.focus);
        let a = self.actors.get(i).ok_or_else(|| format!("no actor[{i}]"))?;
        let sid = subject_id_from_profile(&a.profile);
        let cid = self.community_id.clone();
        self.standings.set(Standing::new(
            &sid,
            StandingScope::community(&cid),
            access,
        ));
        Ok(format!(
            "standing {sid} @ {cid} = {:.2}",
            self.standings
                .access_of(&sid, &StandingScope::community(&cid))
                .unwrap_or(0.0)
        ))
    }

    /// Set cohesion 0..1.
    pub fn cohesion_set(&mut self, v: f64) -> String {
        self.cohesion.cohesion = if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.cohesion.community_id = self.community_id.clone();
        format!("cohesion={:.2}", self.cohesion.cohesion_clamped())
    }

    /// Reward focus for help (standing gain when On).
    pub fn standing_reward(&mut self) -> Result<String, WorldError> {
        let a = self.focused()?;
        let sid = subject_id_from_profile(&a.profile);
        let v = reward_help(&self.social, &mut self.standings, &sid, &self.community_id);
        Ok(format!("standing reward → {v:.2}"))
    }

    /// Focus actor by index.
    pub fn set_focus(&mut self, i: usize) -> Result<String, WorldError> {
        if i >= self.actors.len() {
            return Err(format!("no actor[{i}]").into());
        }
        self.focus = i;
        Ok(format!("focus → [{}] {}", i, self.actors[i].label))
    }

    /// Recompute ecosystem densities from biomes + local hunters.
    pub fn rebalance_ecosystem(&mut self) {
        let people: Vec<&Profile> = self.actors.iter().map(|a| &a.profile).collect();
        self.densities = balance_ecosystem(
            &self.animals,
            &EcosystemInput {
                biome_tags: &self.biome_tags,
                climate: Some(&self.climate),
                people: &people,
                hunt_pressure_scale: 1.0,
            },
        );
    }

    /// Re-derive local majority climate from residents (kit community density).
    pub fn rederive_climate(&mut self) {
        let people: Vec<&Profile> = self.actors.iter().map(|a| &a.profile).collect();
        self.climate = derive_community_context(
            &self.pack,
            &self.community_id,
            &people,
            &self.density,
            Some(self.era_id.clone()),
            Some(&self.items),
        );
        self.climates.insert(self.climate.clone());
    }

    /// Re-derive climates for all known communities (multi-settlement).
    pub fn rederive_all_climates(&mut self) -> String {
        let people: Vec<&Profile> = self.actors.iter().map(|a| &a.profile).collect();
        let mut ids = collect_community_ids(&people, &[self.community_id.clone()]);
        for id in self.treasuries.by_id.keys() {
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }
        ids.sort();
        ids.dedup();
        self.climates.rederive_all(
            &self.pack,
            &ids,
            &people,
            &self.density,
            Some(self.era_id.clone()),
            Some(&self.items),
        );
        // Keep active community climate in sync
        if let Some(c) = self.climates.get(&self.community_id) {
            self.climate = c.clone();
        }
        let mut lines = vec![format!("climates rederived for {} places", ids.len())];
        for id in &ids {
            let n = self
                .climates
                .get(id)
                .map(|c| c.tech_flags.len())
                .unwrap_or(0);
            lines.push(format!("  {id}: tech_flags={n}"));
        }
        lines.join("\n")
    }

    /// Presence + tech floor summary.
    pub fn community_summary(&self) -> String {
        let people: Vec<&Profile> = self.actors.iter().map(|a| &a.profile).collect();
        let sum = community_presence_summary(&self.community_id, &people, &self.density);
        let techs: Vec<_> = self.climate.tech_flags.iter().cloned().collect();
        format!(
            "community={} residents={} travelers={} density_ready={} tech_flags={} {:?}",
            self.community_id,
            sum.residents,
            sum.travelers,
            sum.density_ready,
            techs.len(),
            techs.iter().take(12).cloned().collect::<Vec<_>>()
        )
    }

    /// Set density preset: default|camp|town|city.
    pub fn set_density_preset(&mut self, name: &str) -> Result<String, WorldError> {
        self.density = CommunityDensityConfig::named(name)
            .ok_or_else(|| format!("unknown density `{name}` (default|camp|town|city)"))?;
        self.rederive_climate();
        Ok(format!(
            "density={name} min_sample={} min_fraction={}",
            self.density.min_sample_size, self.density.min_fraction
        ))
    }

    /// Set era lens and rederive climate.
    pub fn set_era(&mut self, era: &str) -> String {
        self.era_id = era.into();
        self.archive.era_id = self.era_id.clone();
        self.rederive_climate();
        format!(
            "era_id={} archive={:?} library={}",
            self.era_id,
            archive_institution_for_era(&self.era_id),
            era_has_library(&self.era_id)
        )
    }

    /// Inscribe skill onto medium. Writer defaults to focus; source may be another actor.
    pub fn inscribe(
        &mut self,
        skill_id: &str,
        medium: RecordMedium,
        source_idx: Option<usize>,
        writer_idx: Option<usize>,
    ) -> Result<String, WorldError> {
        let source_i = source_idx.unwrap_or(self.focus);
        let writer_i = writer_idx.unwrap_or(self.focus);
        if source_i >= self.actors.len() || writer_i >= self.actors.len() {
            return Err("bad actor index".into());
        }
        let source = self.actors[source_i].profile.clone();
        let writer = self.actors[writer_i].profile.clone();
        can_inscribe(
            &self.pack,
            &source,
            &writer,
            skill_id,
            medium,
            &self.stocks,
        )
        .map_err(|e| e.to_string())?;
        let id = format!("doc_{}", self.next_doc);
        self.next_doc += 1;
        let tick = self.tick;
        let doc = inscribe_skill(
            &self.pack,
            &source,
            &writer,
            skill_id,
            medium,
            &mut self.stocks,
            id.clone(),
            Some(tick),
        )
        .map_err(|e| e.to_string())?;
        let note = format!(
            "inscribed {skill_id} on {:?} → {} q={:.2} (writer skill {})",
            medium, doc.id, doc.quality, doc.writer_skill_id
        );
        self.archive.insert(doc);
        self.push_log(note.clone());
        Ok(note)
    }

    /// Forge a skill document (no true source skill required).
    pub fn forge(
        &mut self,
        skill_id: &str,
        medium: RecordMedium,
        forger_idx: Option<usize>,
    ) -> Result<String, WorldError> {
        let fi = forger_idx.unwrap_or(self.focus);
        let forger = self
            .actors
            .get(fi)
            .ok_or("bad forger index")?
            .profile
            .clone();
        let id = format!("doc_{}", self.next_doc);
        self.next_doc += 1;
        let tick = self.tick;
        let doc = forge_skill_document(
            &self.pack,
            &forger,
            skill_id,
            medium,
            &mut self.stocks,
            id.clone(),
            Some(tick),
        )
        .map_err(|e| e.to_string())?;
        let note = format!(
            "FORGED {skill_id} on {:?} → {} true_q={:.2} claimed_q={:.2}",
            medium,
            doc.id,
            doc.quality,
            doc.apparent_quality()
        );
        self.archive.insert(doc);
        self.push_log(note.clone());
        Ok(note)
    }

    /// Inspect document for forgery (focus is reader).
    pub fn inspect_doc(&self, doc_id: &str) -> Result<String, WorldError> {
        let doc = self
            .archive
            .get(doc_id)
            .ok_or_else(|| format!("unknown document `{doc_id}`"))?;
        let reader = &self.focused()?.profile;
        let r = inspect_document(reader, doc);
        Ok(format!(
            "inspect {doc_id}: {:?} (forged={} true_q={:.2} apparent_q={:.2})",
            r,
            doc.is_forged,
            doc.quality,
            doc.apparent_quality()
        ))
    }

    /// Deposit doc to institutional shelf (era + standing when social On).
    pub fn archive_deposit(&mut self, doc_id: &str) -> Result<String, WorldError> {
        let sid = subject_id_from_profile(&self.focused()?.profile);
        let place = self.community_id.clone();
        can_access_archive(
            &self.archive,
            &sid,
            &place,
            &self.social,
            &self.standings,
            None,
        )
        .map_err(|e| e.to_string())?;
        deposit_document(&mut self.archive, doc_id, &place).map_err(|e| e.to_string())?;
        Ok(format!("deposited {doc_id} → institutional @ {place}"))
    }

    /// Withdraw doc to personal stash.
    pub fn archive_withdraw(&mut self, doc_id: &str) -> Result<String, WorldError> {
        let sid = subject_id_from_profile(&self.focused()?.profile);
        let place = self.community_id.clone();
        can_access_archive(
            &self.archive,
            &sid,
            &place,
            &self.social,
            &self.standings,
            None,
        )
        .map_err(|e| e.to_string())?;
        withdraw_document(&mut self.archive, doc_id).map_err(|e| e.to_string())?;
        Ok(format!("withdrew {doc_id} → personal"))
    }

    /// Study a document into focused actor.
    pub fn study(&mut self, doc_id: &str) -> Result<String, WorldError> {
        let doc = self
            .archive
            .get(doc_id)
            .cloned()
            .ok_or_else(|| format!("unknown document `{doc_id}`"))?;
        let focus = self.focus;
        if self.actors.get(focus).is_none() {
            return Err("no focused actor".into());
        }
        // Institutional consult: need access when doc is on shelf
        if doc.location == chronicle_join::DocumentLocation::Institutional {
            let sid = subject_id_from_profile(&self.actors[focus].profile);
            can_access_archive(
                &self.archive,
                &sid,
                &self.community_id,
                &self.social,
                &self.standings,
                None,
            )
            .map_err(|e| e.to_string())?;
        }
        can_study_document(&self.pack, &self.actors[focus].profile, &doc)
            .map_err(|e| e.to_string())?;
        study_document(&self.pack, &mut self.actors[focus].profile, &doc)
            .map_err(|e| e.to_string())?;
        let label = self.actors[focus].label.clone();
        let forge_note = if doc.is_forged { " [forged]" } else { "" };
        self.rederive_climate();
        Ok(format!(
            "{label} studied {} q={:.2}{forge_note} → learned {}",
            doc_id, doc.quality, doc.skill_id
        ))
    }

    /// Archive listing + institution rules + quality.
    pub fn archive_summary(&self) -> String {
        let mut lines = vec![format!(
            "era={} institution={:?} library={} docs={}",
            self.archive.era_id,
            self.archive.institution(),
            era_has_library(&self.archive.era_id),
            self.archive.len()
        )];
        if matches!(
            self.archive.institution(),
            chronicle_join::ArchiveInstitution::None
        ) {
            lines.push(
                "NEO: no library — scrolls stay in personal/camp stashes only".into(),
            );
        }
        for d in self.archive.documents.values() {
            let forge = if d.is_forged { " FORGED" } else { "" };
            lines.push(format!(
                "  {} {:?} {} q={:.2} app={:.2} {:?}{} item={}",
                d.id,
                d.medium,
                d.skill_id,
                d.quality,
                d.apparent_quality(),
                d.location,
                forge,
                d.item_class_id
            ));
        }
        if self.archive.is_empty() {
            lines.push("  (empty)".into());
        }
        lines.join("\n")
    }

    /// Set biomes and rebalance.
    pub fn set_biomes(&mut self, tags: Vec<String>) -> String {
        self.biome_tags = tags.clone();
        // Keep active place node in sync when registered on the graph
        if let Some(node) = self.places.places.get_mut(&self.community_id) {
            node.biome_tags = tags;
        }
        self.rebalance_ecosystem();
        format!(
            "biomes={:?} species_present={}",
            self.biome_tags,
            self.densities.len()
        )
    }

    /// Ecosystem summary lines.
    pub fn ecosystem_lines(&self) -> Vec<String> {
        ecosystem_summary(&self.densities, &self.animals)
    }

    /// Economy health for current era sample.
    pub fn economy_report(&self, era: &str) -> String {
        let refs: Vec<&Profile> = self.actors.iter().map(|a| &a.profile).collect();
        let r = economy_health(&self.pack, era, &refs);
        format!("economy ok={} gaps={:?}", r.ok, r.gaps)
    }

    /// Era transition readiness.
    pub fn era_report(&self, from_era: &str) -> String {
        let refs: Vec<&Profile> = self.actors.iter().map(|a| &a.profile).collect();
        let r = era_transition_readiness(
            &self.pack,
            from_era,
            &refs,
            &self.climate,
            Some(&self.stocks),
        );
        format!("era_transition from {from_era}: ok={} gaps={:?}", r.ok, r.gaps)
    }

    /// Atrophy unused skills on all actors, then rederive climate.
    pub fn atrophy_pass(&mut self) -> String {
        let tick = self.tick;
        let cfg = self.atrophy.clone();
        let mut n = 0;
        for a in &mut self.actors {
            let ev = atrophy_unused_skills(&mut a.profile, tick, &cfg);
            n += ev.len();
        }
        self.rederive_climate();
        format!("atrophy events={n}; climate rederived")
    }

    /// Enter apprentice (or auto-qualified) on focused actor.
    pub fn apprentice(&mut self, occupation_id: &str) -> Result<String, WorldError> {
        if self.actors.get(self.focus).is_none() {
            return Err("no actors".into());
        }
        let techs = self.climate.tech_flags.clone();
        let focus = self.focus;
        let stage = enter_apprentice(
            &self.pack,
            &mut self.actors[focus].profile,
            occupation_id,
            &techs,
        )
        .map_err(|e| e.to_string())?;
        let label = self.actors[focus].label.clone();
        self.rederive_climate();
        Ok(format!("{label} entered {occupation_id} as {stage:?}"))
    }

    /// Advance apprentice → qualified.
    pub fn advance_job(&mut self) -> Result<String, WorldError> {
        if self.actors.get(self.focus).is_none() {
            return Err("no actors".into());
        }
        let techs = self.climate.tech_flags.clone();
        let focus = self.focus;
        advance_occupation(&self.pack, &mut self.actors[focus].profile, &techs)
            .map_err(|e| e.to_string())?;
        Ok(format!(
            "{} advanced to {:?}",
            self.actors[focus].label, self.actors[focus].profile.occupation_stage
        ))
    }

    /// Learn one pass from mentor actor index along a tech skill path.
    pub fn mentor_pass(&mut self, mentor_idx: usize, tech: &str) -> Result<String, WorldError> {
        if mentor_idx >= self.actors.len() {
            return Err(format!("no actor[{mentor_idx}]").into());
        }
        if mentor_idx == self.focus {
            return Err("mentor cannot be self".into());
        }
        if self.actors.get(self.focus).is_none() {
            return Err("no focused actor".into());
        }
        let path = tech_skill_path(&self.pack, tech).map_err(|e| e.to_string())?;
        let learn = self.learn.clone();
        let mentor = self.actors[mentor_idx].profile.clone();
        let focus = self.focus;
        let learned = learn_from_mentor_pass(
            &self.pack,
            &mut self.actors[focus].profile,
            &mentor,
            &path,
            &learn,
        )
        .map_err(|e| e.to_string())?;
        let label = self.actors[focus].label.clone();
        self.rederive_climate();
        Ok(format!("{label} learned from [{mentor_idx}]: {learned:?}"))
    }

    /// Probe can_use for an item class under local climate.
    pub fn probe_item(&self, item_class_id: &str) -> Result<String, WorldError> {
        let item = self
            .items
            .get(item_class_id)
            .ok_or_else(|| format!("unknown item `{item_class_id}`"))?;
        let req = use_requirement_for_item(item);
        let a = self.focused()?;
        let outcome = can_use(&a.profile, &self.climate, &req);
        Ok(format!(
            "can_use {item_class_id}: {:?}",
            match &outcome {
                UseOutcome::Allowed { frontier, effectiveness } => {
                    format!("Allowed frontier={frontier} eff={effectiveness:.2}")
                }
                other => format!("{other:?}"),
            }
        ))
    }

    /// Rest body (fatigue relief + stamina).
    pub fn rest(&mut self) -> Result<String, WorldError> {
        let a = self.focused_mut()?;
        a.body
            .apply(&Action::Rest {
                fatigue_relief: 10.0,
                stamina_gain: 15.0,
            })
            .map_err(|e| e.to_string())?;
        Ok(format!(
            "{} rested sta={:.1} fatigue={:.1}",
            a.label, a.body.channels.stamina, a.body.channels.fatigue
        ))
    }

    /// List recipes (id → output).
    pub fn list_recipes(&self) -> String {
        let mut lines: Vec<_> = self
            .recipes
            .iter()
            .map(|r| format!("{} → {}×{}", r.id, r.output_count, r.output_item_class))
            .collect();
        lines.sort();
        if lines.is_empty() {
            "(no recipes)".into()
        } else {
            lines.join("\n")
        }
    }

    /// Rank who can craft a recipe.
    pub fn crafters_for(&self, recipe_id: &str) -> Result<String, WorldError> {
        let recipe = self.recipes.require(recipe_id).map_err(|e| e.to_string())?;
        let refs: Vec<&Profile> = self.actors.iter().map(|a| &a.profile).collect();
        let ranked = find_crafters(&refs, recipe);
        if ranked.is_empty() {
            return Ok(format!("no crafters for {recipe_id}"));
        }
        let lines: Vec<_> = ranked
            .iter()
            .map(|(i, score)| {
                format!(
                    "[{i}] {} score={score}",
                    self.actors.get(*i).map(|a| a.label.as_str()).unwrap_or("?")
                )
            })
            .collect();
        Ok(lines.join("\n"))
    }

    /// Add stock.
    pub fn stock_add(&mut self, id: &str, n: u64) -> String {
        self.stocks.add(id, n);
        format!("stock {id} = {}", self.stocks.get(id))
    }

    /// Try craft recipe by id.
    pub fn try_craft(&mut self, recipe_id: &str) -> Result<String, WorldError> {
        let recipe = self
            .recipes
            .require(recipe_id)
            .map_err(|e| e.to_string())?
            .clone();
        let focus = self.focus;
        let profile = self
            .actors
            .get(focus)
            .ok_or("no actor")?
            .profile
            .clone();
        can_craft(&profile, &self.stocks, &recipe).map_err(|e| e.to_string())?;
        let (out, n) = craft(&profile, &mut self.stocks, &recipe).map_err(|e| e.to_string())?;
        let tick = self.tick;
        let cid = self.community_id.clone();
        let focus = self.focus;
        if let Some(a) = self.actors.get_mut(focus) {
            deposit_crafted(&mut a.bag, &out, n as u64, recipe_id, &cid, tick);
        }
        Ok(format!("crafted {n}× {out} via {recipe_id} → bag"))
    }

    /// Status blurb.
    pub fn status_text(&self) -> String {
        let date = civil_date(self.tick, &self.calendar);
        let factors = season_factors_at(self.tick, &self.calendar);
        let mut lines = vec![
            format!(
                "content {} · tick {} · {} · era {} · community {} · biomes {:?}",
                self.pack.content_version(),
                self.tick,
                format_civil_date(&date, &factors),
                self.era_id,
                self.community_id,
                self.biome_tags
            ),
            format!(
                "actors {} · focus {} · climate_techs {} · weapon_feels {} · animals {} · items {}",
                self.actors.len(),
                self.focus,
                self.climate.tech_flags.len(),
                self.weapons.len(),
                self.animals.len(),
                self.items.len()
            ),
        ];
        if let Ok(a) = self.focused() {
            let occ = if a.profile.occupation_id.is_empty() {
                "(unassigned)"
            } else {
                a.profile.occupation_id.as_str()
            };
            lines.push(format!(
                "focus={} occ={} stage={:?} alive={} hp={:.1} sta={:.1} weapon={} block={}",
                a.label,
                occ,
                a.profile.occupation_stage,
                a.body.alive,
                a.body.channels.health,
                a.body.channels.stamina,
                a.combat.weapon_class_id,
                a.combat.block_held
            ));
            let skills: Vec<_> = a.profile.skill_ids.iter().take(8).cloned().collect();
            lines.push(format!("skills (first): {skills:?}"));
            if let Some(d) = a.profile.active_residency_display() {
                lines.push(format!("residency: {d}"));
            }
        }
        lines.push(format!(
            "stocks={} · {}={}",
            self.stocks.amounts.len(),
            self.currency_id,
            self.ledger.get(&self.currency_id)
        ));
        lines.join("\n")
    }

    /// Passport JSON for focus.
    pub fn passport_json(&self) -> Result<String, WorldError> {
        let a = self.focused()?;
        let p = export_passport(&a.profile);
        serde_json::to_string_pretty(&p).map_err(|e| e.to_string().into())
    }

    /// Round-trip passport import into a new actor (proves interop path).
    pub fn passport_import_clone(&mut self) -> Result<String, WorldError> {
        let json = self.passport_json()?;
        let passport: era_skills::Passport =
            serde_json::from_str(&json).map_err(|e| e.to_string())?;
        let profile = import_passport(passport, None).map_err(|e| e.to_string())?;
        let label = format!("passport_{}", profile.seed);
        let idx = self.push_actor(label.clone(), profile, false)?;
        Ok(format!("imported passport as actor[{idx}] {label}"))
    }

    /// List actors.
    pub fn list_actors(&self) -> String {
        if self.actors.is_empty() {
            return "(no actors)".into();
        }
        self.actors
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let mark = if i == self.focus { "*" } else { " " };
                let occ = if a.profile.occupation_id.is_empty() {
                    "-"
                } else {
                    a.profile.occupation_id.as_str()
                };
                format!(
                    "{mark}[{i}] {} occ={} stage={:?} hp={:.0} w={}",
                    a.label,
                    occ,
                    a.profile.occupation_stage,
                    a.body.channels.health,
                    a.combat.weapon_class_id
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Seed a small village for quick testing.
    pub fn seed_demo_village(&mut self) -> Result<String, WorldError> {
        self.era_id = "NEO".into();
        self.mint_arrival_pc("NEO")?;
        for job in [
            "job_big_game_hunter",
            "job_small_game_hunter",
            "job_predator_warden",
            "job_herd_follower",
            "job_butcher",
            "job_plant_selector",
            "job_village_potter",
            "job_shelter_builder",
        ] {
            let _ = self.mint_job_npc("NEO", job);
        }
        self.stocks.add("res_wood_raw", 20);
        self.stocks.add("res_clay", 10);
        self.stocks.add("res_hide", 6);
        self.stocks.add("res_sinew", 6);
        self.ledger.credit(&self.currency_id, 50);
        self.rebalance_ecosystem();
        self.rederive_climate();
        Ok(format!(
            "demo village: {} actors, climate_techs={}, stocks ready",
            self.actors.len(),
            self.climate.tech_flags.len()
        ))
    }

    fn defense_input<'a>(&'a self, people: &'a [&'a Profile], mask: Option<&'a [bool]>) -> DefenseInput<'a> {
        let coh = defense_cohesion_multiplier(&self.social, Some(&self.cohesion));
        DefenseInput {
            animals: &self.animals,
            densities: &self.densities,
            people,
            climate: Some(&self.climate),
            max_deploy: 0,
            threat_scale: 1.0,
            cohesion_multiplier: coh,
            deploy_mask: mask,
        }
    }

    /// Assess NPC community defense vs current predator densities.
    pub fn defense_assess(&self) -> String {
        let people: Vec<&Profile> = self.actors.iter().map(|a| &a.profile).collect();
        let mask: Vec<bool> = self
            .actors
            .iter()
            .map(|a| {
                will_deploy_defense(
                    &self.social,
                    &self.standings,
                    Some(&self.cohesion),
                    &a.profile,
                    &self.community_id,
                )
            })
            .collect();
        let input = self.defense_input(&people, Some(&mask));
        let a = assess_community_defense(&input);
        let mut lines = vec![
            format!(
                "posture={:?} defense={:.2} threat={:.2} livestock_dens={:.2} climate_x={:.2}",
                a.posture,
                a.defense_score,
                a.threat_score,
                a.livestock_density,
                a.climate_defense_bonus
            ),
            "defenders:".into(),
        ];
        if a.defenders.is_empty() {
            lines.push("  (none — unready)".into());
        }
        for d in a.defenders.iter().take(8) {
            let label = self
                .actors
                .get(d.index)
                .map(|x| x.label.as_str())
                .unwrap_or("?");
            lines.push(format!(
                "  [{}] {} score={:.2} {:?}",
                d.index, label, d.score, d.reasons
            ));
        }
        lines.push("threats:".into());
        if a.threats.is_empty() {
            lines.push("  (none)".into());
        }
        for t in a.threats.iter().take(8) {
            lines.push(format!(
                "  {} dens={:.3} threat={:.2} pressure={:.3}",
                t.animal_id, t.density, t.threat, t.pressure
            ));
        }
        lines.join("\n")
    }

    /// Resolve a predator/raid defense night; apply density + stock + stamina.
    pub fn defense_resolve(&mut self, threat_scale: f64) -> Result<String, WorldError> {
        self.rebalance_ecosystem();
        let people: Vec<&Profile> = self.actors.iter().map(|a| &a.profile).collect();
        let mask: Vec<bool> = self
            .actors
            .iter()
            .map(|a| {
                will_deploy_defense(
                    &self.social,
                    &self.standings,
                    Some(&self.cohesion),
                    &a.profile,
                    &self.community_id,
                )
            })
            .collect();
        let mut input = self.defense_input(&people, Some(&mask));
        input.threat_scale = threat_scale;
        let r = resolve_community_defense(&input);
        apply_density_multipliers(&mut self.densities, &r.density_multipliers);
        apply_stock_losses(&mut self.stocks, &r.stock_losses);
        let residents = self
            .actors
            .iter()
            .filter(|a| a.profile.is_resident_of(&self.community_id))
            .count();
        apply_defense_to_cohesion(
            &mut self.cohesion,
            r.held,
            residents,
            r.deployed.len(),
        );
        // Reward deployers with community standing when social On
        let cid = self.community_id.clone();
        for idx in &r.deployed {
            if let Some(a) = self.actors.get(*idx) {
                let sid = subject_id_from_profile(&a.profile);
                reward_help(&self.social, &mut self.standings, &sid, &cid);
            }
            if let Some(a) = self.actors.get_mut(*idx) {
                if r.stamina_cost_each > 0.0 {
                    let _ = a.body.apply(&Action::SpendStamina {
                        amount: r.stamina_cost_each,
                    });
                }
            }
        }
        let mut lines = vec![format!(
            "defense resolve held={} def={:.2} thr={:.2} deployed={:?} stamina_each={:.1} cohesion={:.2}",
            r.held,
            r.defense_score,
            r.threat_score,
            r.deployed,
            r.stamina_cost_each,
            self.cohesion.cohesion_clamped()
        )];
        lines.extend(r.notes);
        if !r.stock_losses.is_empty() {
            lines.push(format!("stock_losses={:?}", r.stock_losses));
        }
        if !r.density_multipliers.is_empty() {
            lines.push(format!("density_mult={:?}", r.density_multipliers));
        }
        let msg = lines.join("\n");
        self.push_log(format!(
            "defense held={} deployed={} cohesion={:.2}",
            r.held,
            r.deployed.len(),
            self.cohesion.cohesion_clamped()
        ));
        Ok(msg)
    }

    /// Holdings + soft empire influence for focus or actor (PC and NPC same path).
    pub fn holdings_report(&self, actor_idx: Option<usize>) -> Result<String, WorldError> {
        let i = actor_idx.unwrap_or(self.focus);
        let a = self.actors.get(i).ok_or_else(|| format!("no actor[{i}]"))?;
        let holdings = list_community_holdings(&a.profile, &self.standings, &self.social);
        let infl = empire_influence(&a.profile, &self.standings, &self.social);
        let seats = holdings_at_least(&a.profile, &self.standings, &self.social, HoldingTier::Resident);
        let mut lines = vec![
            format!(
                "[{i}] {} subject={} influence={:.2} resident_seats={seats} social={:?}",
                a.label,
                subject_id_from_profile(&a.profile),
                infl,
                self.social.mode
            ),
            "holdings (PC and NPC use the same standing → multi-community empire path):".into(),
        ];
        if holdings.is_empty() {
            lines.push("  (none yet — gain standing, then settle)".into());
        }
        for h in holdings {
            lines.push(format!(
                "  {} standing={:.2} resident={} tier={:?}",
                h.community_id, h.standing, h.is_resident, h.tier
            ));
        }
        Ok(lines.join("\n"))
    }

    /// Tax private stocks into active community treasury.
    pub fn tax_levy(&mut self, resource_id: &str, amount: u64) -> Result<String, WorldError> {
        let mut amounts = BTreeMap::new();
        amounts.insert(resource_id.to_string(), amount);
        let t = self.treasuries.get_or_create(&self.community_id);
        levy_resources(&mut self.stocks, t, &amounts).map_err(|e| e.to_string())?;
        Ok(format!(
            "levy {amount} {resource_id} → treasury {} (now {})",
            self.community_id,
            t.stocks.get(resource_id)
        ))
    }

    /// Tribute from one community treasury to another.
    pub fn tribute(
        &mut self,
        from_id: &str,
        to_id: &str,
        resource_id: &str,
        amount: u64,
    ) -> Result<String, WorldError> {
        // split mutable access via remove/reinsert
        let mut from = self
            .treasuries
            .by_id
            .remove(from_id)
            .unwrap_or_else(|| chronicle_join::CommunityTreasury::new(from_id));
        let mut to = self
            .treasuries
            .by_id
            .remove(to_id)
            .unwrap_or_else(|| chronicle_join::CommunityTreasury::new(to_id));
        let mut res = BTreeMap::new();
        res.insert(resource_id.to_string(), amount);
        let r = transfer_tribute(&mut from, &mut to, &res, None, 0);
        self.treasuries.by_id.insert(from_id.into(), from);
        self.treasuries.by_id.insert(to_id.into(), to);
        r.map_err(|e| e.to_string())?;
        Ok(format!(
            "tribute {amount} {resource_id}: {from_id} → {to_id}"
        ))
    }

    /// Treasury report for active or named community.
    pub fn treasury_report(&self, community_id: Option<&str>) -> String {
        let cid = community_id.unwrap_or(&self.community_id);
        match self.treasuries.get(cid) {
            None => format!("treasury {cid}: (empty)"),
            Some(t) => {
                let mut lines = vec![format!("treasury {cid}:")];
                if t.stocks.amounts.is_empty() {
                    lines.push("  stocks: (none)".into());
                } else {
                    for (k, v) in &t.stocks.amounts {
                        lines.push(format!("  {k} = {v}"));
                    }
                }
                lines.join("\n")
            }
        }
    }

    /// Rank executive seat candidates in active community.
    pub fn seat_report(&self, seat_name: &str) -> Result<String, WorldError> {
        let seat = match seat_name {
            "elder" => ExecutiveSeat::Elder,
            "council" => ExecutiveSeat::Council,
            "archive" => ExecutiveSeat::Archive,
            "treasury" => ExecutiveSeat::Treasury,
            "levy" => ExecutiveSeat::Levy,
            "steward" => ExecutiveSeat::Steward,
            "watch" => ExecutiveSeat::Watch,
            _ => {
                return Err(format!(
                    "unknown seat `{seat_name}` (elder|council|archive|treasury|levy|steward|watch)"
                )
                .into())
            }
        };
        let people: Vec<&Profile> = self.actors.iter().map(|a| &a.profile).collect();
        let ranked = rank_seat_candidates(
            &people,
            seat,
            &self.community_id,
            &self.standings,
            &self.social,
        );
        let mut lines = vec![format!(
            "seat {:?} @ {} (era min {})",
            seat,
            self.community_id,
            seat.min_era()
        )];
        if ranked.is_empty() {
            lines.push("  (no competent candidates)".into());
        }
        for c in ranked.iter().take(6) {
            let label = self
                .actors
                .get(c.index)
                .map(|a| a.label.as_str())
                .unwrap_or("?");
            lines.push(format!(
                "  [{}] {} score={:.2} competence={:.2} standing={:.2} resident={}",
                c.index, label, c.score, c.competence, c.standing, c.is_resident
            ));
        }
        Ok(lines.join("\n"))
    }

    /// NPC/PC AI: which community to pursue next.
    pub fn seatseek_report(&self, actor_idx: Option<usize>) -> Result<String, WorldError> {
        let i = actor_idx.unwrap_or(self.focus);
        let a = self.actors.get(i).ok_or_else(|| format!("no actor[{i}]"))?;
        let people: Vec<&Profile> = self.actors.iter().map(|x| &x.profile).collect();
        let mut ids = collect_community_ids(&people, &[
            self.community_id.clone(),
            "port_ash".into(),
            "inland_mill".into(),
            "hillfort".into(),
        ]);
        ids.sort();
        ids.dedup();
        let ranked = rank_seat_seek_targets(&a.profile, &self.standings, &self.social, &ids);
        let mut lines = vec![format!(
            "seatseek [{}] {} influence={:.2}",
            i,
            a.label,
            empire_influence(&a.profile, &self.standings, &self.social)
        )];
        for t in ranked.iter().take(5) {
            lines.push(format!(
                "  {} score={:.2} tier={:?} standing={:.2} {:?}",
                t.community_id, t.score, t.tier, t.standing, t.reasons
            ));
        }
        if let Some(g) = suggest_next_standing_goal(&a.profile, &self.standings, &self.social, &ids)
        {
            lines.push(format!("suggest next: {} ({:?})", g.community_id, g.reasons));
        }
        Ok(lines.join("\n"))
    }

    /// List seats for current era.
    pub fn seats_for_era(&self) -> String {
        let seats = ExecutiveSeat::for_era(&self.era_id);
        format!(
            "era {} executive seats: {:?}",
            self.era_id,
            seats
                .iter()
                .map(|s| format!("{s:?}"))
                .collect::<Vec<_>>()
        )
    }

    /// Biome × resource × economy audit (and optional seed fill).
    pub fn balance_audit(&self, richness: f64) -> String {
        let audit = audit_biome_economy(
            &self.resources,
            &self.biome_tags,
            richness,
            Some(&self.pack),
            Some(&self.era_id),
            Some(&self.densities),
        );
        let mut lines = vec![
            format!(
                "balance audit biomes={:?} richness={:.2} mean_abundance={:.3}",
                audit.biomes, audit.richness, audit.mean_abundance
            ),
        ];
        // Top / bottom resources
        let mut pairs: Vec<_> = audit.resources.iter().collect();
        pairs.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap_or(std::cmp::Ordering::Equal));
        lines.push("top availability:".into());
        for (id, v) in pairs.iter().take(8) {
            lines.push(format!("  {id} = {v:.3}"));
        }
        lines.push("bottom availability:".into());
        for (id, v) in pairs.iter().rev().take(5) {
            lines.push(format!("  {id} = {v:.3}"));
        }
        if !audit.scaled_transition_floors.is_empty() {
            lines.push("scaled transition floors:".into());
            for (id, n) in &audit.scaled_transition_floors {
                lines.push(format!("  {id} need {n}"));
            }
        }
        let factors = self.season_now();
        let seasonal_r = seasonal_richness(richness, &factors);
        let levy_frac =
            chronicle_join::DEFAULT_LEVY_FRACTION * levy_season_scale(&factors);
        let levy = suggested_levy_from_private(
            &self.stocks,
            &self.resources,
            &self.biome_tags,
            seasonal_r,
            levy_frac,
        );
        lines.push(format!(
            "season {} crop={:.2} lean={} levy_scale={:.2}",
            factors.season_id,
            factors.crop,
            factors.lean,
            levy_season_scale(&factors)
        ));
        if !levy.is_empty() {
            lines.push("suggested levy (from private stocks):".into());
            for (id, n) in &levy {
                lines.push(format!("  {id} × {n}"));
            }
        }
        for n in audit.notes {
            lines.push(format!("note: {n}"));
        }
        lines.join("\n")
    }

    /// Dump occupation influence weights for current biomes / era (no mint).
    ///
    /// `leadership`: when true, use era leadership intensity (amplifier preview).
    pub fn influence_report(&self, richness: f64, leadership: bool) -> String {
        let intensity = influence_intensity_for_era(&self.era_id, leadership);
        let occs: Vec<_> = self
            .pack
            .occupation_ids_for_era(&self.era_id)
            .filter_map(|id| self.pack.get_occupation(id))
            .collect();
        let weights = occupation_influence_weights(
            occs.iter().copied(),
            &self.resources,
            &self.biome_tags,
            richness,
            intensity,
        );
        let mut pairs: Vec<_> = weights.iter().collect();
        pairs.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap_or(std::cmp::Ordering::Equal));
        let mut lines = vec![
            format!(
                "occupation influence era={} biomes={:?} richness={:.2} intensity={:.2} leadership={} ({} jobs)",
                self.era_id,
                self.biome_tags,
                richness,
                intensity,
                leadership,
                pairs.len()
            ),
            format!(
                "curve: NEO=0 (no place job-weight) · base BRZ+={:.2} · lead BRZ={:.2} IRN={:.2} CLA+={:.2}",
                INFLUENCE_INTENSITY_BASE,
                chronicle_join::INFLUENCE_INTENSITY_LEADERSHIP_BRZ,
                chronicle_join::INFLUENCE_INTENSITY_LEADERSHIP_IRN,
                chronicle_join::INFLUENCE_INTENSITY_LEADERSHIP_CLA_PLUS
            ),
            "weights (desc):".into(),
        ];
        for (id, w) in &pairs {
            let aff_n = self
                .pack
                .get_occupation(id)
                .map(|o| o.resource_affinity.len())
                .unwrap_or(0);
            let tag = if aff_n == 0 { "neutral" } else { "affinity" };
            lines.push(format!("  {id:36} {w:.4}  ({tag})"));
        }
        lines.push(
            "tip: mint influence N [era] [r] [lead|base] — mild prior; lead amplifies only".into(),
        );
        lines.join("\n")
    }

    /// Histogram of N background mints under influence (does not add actors).
    pub fn influence_sample(
        &self,
        n: usize,
        era: &str,
        richness: f64,
        base_seed: u64,
        leadership: bool,
    ) -> Result<String, WorldError> {
        if n == 0 {
            return Err("influence sample N must be ≥ 1".into());
        }
        if self.pack.get_era(era).is_none() {
            return Err(format!("unknown era `{era}`").into());
        }
        let intensity = influence_intensity_for_era(era, leadership);
        let occs: Vec<_> = self
            .pack
            .occupation_ids_for_era(era)
            .filter_map(|id| self.pack.get_occupation(id))
            .collect();
        let weights = occupation_influence_weights(
            occs.iter().copied(),
            &self.resources,
            &self.biome_tags,
            richness,
            intensity,
        );
        let constraints = MintConstraints::default();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for i in 0..n {
            let seed = base_seed.wrapping_add(i as u64);
            let p = mint_background_weighted(
                &self.pack,
                era,
                seed,
                &constraints,
                Some(&weights),
            )
            .map_err(|e| e.to_string())?;
            *counts.entry(p.occupation_id).or_default() += 1;
        }
        let mut ranked: Vec<_> = counts.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut lines = vec![
            format!(
                "influence sample n={n} era={era} biomes={:?} richness={richness:.2} intensity={intensity:.2} leadership={leadership} base_seed={base_seed}",
                self.biome_tags
            ),
            "occupation counts:".into(),
        ];
        for (id, c) in ranked.iter().take(16) {
            let pct = 100.0 * (*c as f64) / (n as f64);
            lines.push(format!("  {id:36} {c:4}  ({pct:5.1}%)"));
        }
        if ranked.len() > 16 {
            lines.push(format!("  … {} more occupations", ranked.len() - 16));
        }
        lines.push(format!("distinct occupations: {}", ranked.len()));
        Ok(lines.join("\n"))
    }

    /// Mint N background residents using place influence weights.
    pub fn mint_influence_npcs(
        &mut self,
        n: usize,
        era: &str,
        richness: f64,
        leadership: bool,
    ) -> Result<String, WorldError> {
        if n == 0 {
            return Err("mint influence N must be ≥ 1".into());
        }
        if n > 100 {
            return Err("mint influence N capped at 100 (use balance influence sample for large N)".into());
        }
        if self.pack.get_era(era).is_none() {
            return Err(format!("unknown era `{era}`").into());
        }
        let intensity = influence_intensity_for_era(era, leadership);
        let tick = self.tick;
        let cid = self.community_id.clone();
        let constraints = MintConstraints::default();
        let mut lines = Vec::new();
        for _ in 0..n {
            let seed = self.alloc_seed();
            let mut profile = mint_background_with_influence(
                &self.pack,
                &self.resources,
                era,
                seed,
                &constraints,
                &self.biome_tags,
                richness,
                intensity,
            )
            .map_err(|e| e.to_string())?;
            profile.become_resident(&cid, Some(tick));
            let job = profile.occupation_id.clone();
            let label = format!("{job}_{seed}");
            let idx = self.push_actor(label.clone(), profile, false)?;
            lines.push(format!(
                "actor[{idx}] {label} resident (influence i={intensity:.2})"
            ));
        }
        self.rebalance_ecosystem();
        self.rederive_climate();
        self.push_log(format!(
            "minted {n} influence residents era={era} intensity={intensity:.2} biomes={:?}",
            self.biome_tags
        ));
        Ok(lines.join("\n"))
    }

    /// Refill private stocks from biome seed (scales with richness, season crop, actor count).
    pub fn balance_seed(&mut self, richness: f64) -> String {
        let pop = (self.actors.len().max(1) as f64) * 0.5;
        let factors = self.season_now();
        let seasonal_r = seasonal_richness(richness, &factors);
        let seeded = seed_stocks_for_biomes(
            &self.resources,
            &self.biome_tags,
            seasonal_r,
            pop,
            4.0,
        );
        let mut added = 0u64;
        for (id, n) in &seeded.amounts {
            self.stocks.add(id, *n);
            added += n;
        }
        format!(
            "seeded +{added} units biomes={:?} richness={richness:.2}×crop={:.2}→{:.2} season={} pop_scale={pop:.1}",
            self.biome_tags,
            factors.crop,
            seasonal_r,
            factors.season_id
        )
    }

    /// Apply suggested levy into active treasury (lean seasons soften fraction).
    pub fn tax_suggested(&mut self, richness: f64) -> Result<String, WorldError> {
        let factors = self.season_now();
        let seasonal_r = seasonal_richness(richness, &factors);
        let levy_frac =
            chronicle_join::DEFAULT_LEVY_FRACTION * levy_season_scale(&factors);
        let levy = suggested_levy_from_private(
            &self.stocks,
            &self.resources,
            &self.biome_tags,
            seasonal_r,
            levy_frac,
        );
        if levy.is_empty() {
            return Ok("suggested levy empty (no private stocks)".into());
        }
        let t = self.treasuries.get_or_create(&self.community_id);
        levy_resources(&mut self.stocks, t, &levy).map_err(|e| e.to_string())?;
        Ok(format!(
            "applied suggested levy → treasury {}: {:?}",
            self.community_id, levy
        ))
    }

    /// Scenario: two settlements; PC + ambitious NPC build dual residencies (proto-empire).
    pub fn scenario_empire(&mut self) -> Result<String, WorldError> {
        self.social = SocialConfig::enabled();
        self.actors.clear();
        self.focus = 0;
        self.next_seed = 2000;
        self.standings = StandingBook::new();
        self.community_id = "port_ash".into();
        self.cohesion = CommunityCohesion::ideal("port_ash");
        self.mint_arrival_pc("NEO")?;
        self.mint_job_npc("NEO", "job_big_game_hunter")?; // ambitious NPC seed (same path as PC)
        // Second town exists only as social targets until host places people
        let pc = 0usize;
        let npc = 1usize;
        let pc_id = subject_id_from_profile(&self.actors[pc].profile);
        let npc_id = subject_id_from_profile(&self.actors[npc].profile);
        for (sid, town, access) in [
            (pc_id.as_str(), "port_ash", 0.75),
            (pc_id.as_str(), "inland_mill", 0.70),
            (npc_id.as_str(), "port_ash", 0.60),
            (npc_id.as_str(), "inland_mill", 0.85),
        ] {
            self.standings.set(Standing::new(
                sid,
                StandingScope::community(town),
                access,
            ));
        }
        // Accept residencies in both places for both actors
        for (idx, towns) in [
            (pc, ["port_ash", "inland_mill"]),
            (npc, ["port_ash", "inland_mill"]),
        ] {
            for town in towns {
                self.focus = idx;
                self.community_id = town.into();
                let _ = self.settle();
            }
        }
        self.focus = pc;
        self.community_id = "port_ash".into();
        self.stocks.add("res_grain", 20);
        self.treasuries.get_or_create("port_ash");
        self.treasuries.get_or_create("inland_mill");
        self.rederive_all_climates();
        Ok(format!(
            "scenario empire: social On; dual residencies + treasuries + multi-climates\n{}\n---\n{}\n{}",
            self.holdings_report(Some(pc))?,
            self.holdings_report(Some(npc))?,
            self.rederive_all_climates()
        ))
    }

    /// Scenario: fractured town — low cohesion, PC traveler with low standing.
    pub fn scenario_fractured(&mut self) -> Result<String, WorldError> {
        self.seed_demo_village()?;
        self.social = SocialConfig::enabled();
        self.cohesion = CommunityCohesion {
            community_id: self.community_id.clone(),
            cohesion: 0.25,
            free_rider_pressure: 0.7,
            fear_pressure: 0.4,
        };
        // Focus PC (0): traveler, low standing
        self.focus = 0;
        if let Some(pc) = self.actors.get_mut(0) {
            pc.profile.enter_as_traveler(&self.community_id, Some(self.tick));
            // leave any resident status
        }
        let sid = subject_id_from_profile(&self.actors[0].profile);
        self.standings.set(Standing::new(
            &sid,
            StandingScope::community(&self.community_id),
            0.15,
        ));
        // Residents get mid standing so some still deploy
        for a in self.actors.iter().skip(1) {
            let id = subject_id_from_profile(&a.profile);
            self.standings.set(Standing::new(
                id,
                StandingScope::community(&self.community_id),
                0.5,
            ));
        }
        Ok(
            "scenario fractured: social On, cohesion=0.25, PC traveler standing=0.15 — try settle / defend / mentor"
                .into(),
        )
    }

    /// Check mentor social gate between focus (learner) and actor teacher.
    pub fn mentor_social_check(&self, teacher_idx: usize) -> Result<String, WorldError> {
        let learner = self.focused()?;
        let teacher = self
            .actors
            .get(teacher_idx)
            .ok_or_else(|| format!("no actor[{teacher_idx}]"))?;
        match will_mentor(
            &self.social,
            &self.standings,
            Some(&self.cohesion),
            &teacher.profile,
            &learner.profile,
            &self.community_id,
        ) {
            Ok(()) => Ok(format!(
                "will_mentor: OK (social={:?})",
                self.social.mode
            )),
            Err(e) => Ok(format!("will_mentor: DENY {e:?}")),
        }
    }

    /// List focused (or actor) bag.
    pub fn bag_report(&self, actor_idx: Option<usize>) -> Result<String, WorldError> {
        let i = actor_idx.unwrap_or(self.focus);
        let a = self.actors.get(i).ok_or_else(|| format!("no actor[{i}]"))?;
        let mut lines = vec![format!("[{i}] {} bag ({} classes):", i, a.bag.len())];
        if a.bag.is_empty() {
            lines.push("  (empty)".into());
        }
        for l in a.bag.iter() {
            lines.push(format!(
                "  {} × {}  prov={:?} src={:?}",
                l.item_class_id, l.qty, l.provenance.kind, l.provenance.source
            ));
        }
        Ok(lines.join("\n"))
    }

    /// Add items to bag (sandbox cheat / loot).
    pub fn bag_add(
        &mut self,
        item_class_id: &str,
        qty: u64,
        actor_idx: Option<usize>,
    ) -> Result<String, WorldError> {
        let i = actor_idx.unwrap_or(self.focus);
        let a = self.actors.get_mut(i).ok_or_else(|| format!("no actor[{i}]"))?;
        a.bag.add(
            item_class_id,
            qty,
            InventoryProvenance::loot("sandbox", self.tick),
        );
        Ok(format!(
            "bag +{qty} {item_class_id} (now {})",
            a.bag.qty(item_class_id)
        ))
    }

    /// Transfer items between actors.
    pub fn bag_give(
        &mut self,
        to_idx: usize,
        item_class_id: &str,
        qty: u64,
    ) -> Result<String, WorldError> {
        let from = self.focus;
        if from == to_idx {
            return Err("cannot give to self".into());
        }
        if self.actors.get(from).is_none() || self.actors.get(to_idx).is_none() {
            return Err("bad actor index".into());
        }
        // split bags via swap
        let mut from_bag = std::mem::take(&mut self.actors[from].bag);
        let mut to_bag = std::mem::take(&mut self.actors[to_idx].bag);
        let r = transfer_items(&mut from_bag, &mut to_bag, item_class_id, qty);
        self.actors[from].bag = from_bag;
        self.actors[to_idx].bag = to_bag;
        r.map_err(|e| e.to_string())?;
        Ok(format!(
            "gave {qty} {item_class_id}: [{from}] → [{to_idx}]"
        ))
    }

    /// Tax items from focus bag into community treasury bag.
    pub fn bag_tax(&mut self, item_class_id: &str, qty: u64) -> Result<String, WorldError> {
        let focus = self.focus;
        let cid = self.community_id.clone();
        let tick = self.tick;
        let mut amounts = BTreeMap::new();
        amounts.insert(item_class_id.to_string(), qty);
        let mut person_bag = std::mem::take(
            &mut self
                .actors
                .get_mut(focus)
                .ok_or("no actor")?
                .bag,
        );
        let t = self.treasuries.get_or_create(&cid);
        let r = levy_items(&mut person_bag, t, &amounts, &cid, tick);
        if let Some(a) = self.actors.get_mut(focus) {
            a.bag = person_bag;
        }
        r.map_err(|e| e.to_string())?;
        Ok(format!(
            "bag tax {qty} {item_class_id} → treasury {cid}"
        ))
    }

    /// Export World Snapshot v1 + extensions v1 (economy, places, contracts, …).
    pub fn export_snapshot(&self, server_id: Option<&str>, seq: Option<u64>) -> Result<String, WorldError> {
        let actors: Vec<SnapshotActor> = self
            .actors
            .iter()
            .map(|a| SnapshotActor {
                label: a.label.clone(),
                is_player: a.is_player,
                profile: a.profile.clone(),
                body: a.body.clone(),
                weapon_class_id: Some(a.combat.weapon_class_id.clone()),
                shield_class_id: a.shield_class_id.clone(),
                armor_class_ids: a.armor_class_ids.clone(),
                block_held: a.combat.block_held,
                inventory: a.bag.clone(),
            })
            .collect();
        let extensions = pack_snapshot_extensions(
            Some(&self.stocks),
            Some(&self.ledger),
            Some(&self.currency_id),
            Some(&self.places),
            Some(&self.treasuries),
            Some(&self.calendar),
            Some(&self.contracts),
            Some(&self.conflicts),
            Some(&self.archive),
            Some(&self.social),
            Some(&self.standings),
            Some(&self.cohesion),
            Some(&self.densities),
        )
        .map_err(|e| e.to_string())?;
        let snap = export_world_snapshot(
            self.pack.content_version(),
            self.tick,
            &self.era_id,
            &self.community_id,
            self.focus,
            self.next_seed,
            self.next_doc,
            self.biome_tags.clone(),
            actors,
            SnapshotAuthority {
                server_id: server_id.map(|s| s.into()),
                snapshot_seq: seq,
                taken_unix_ms: None,
            },
            extensions,
        )
        .map_err(|e| e.to_string())?;
        world_snapshot_to_json(&snap).map_err(|e| e.to_string().into())
    }

    /// Import snapshot (strict content_version match to loaded pack).
    pub fn import_snapshot_json(&mut self, json: &str) -> Result<String, WorldError> {
        let snap = load_world_snapshot_json(json, Some(self.pack.content_version()))
            .map_err(|e| e.to_string())?;
        self.apply_snapshot(snap)
    }

    /// Apply an already-validated snapshot into this host session.
    pub fn apply_snapshot(&mut self, snap: chronicle_join::WorldSnapshot) -> Result<String, WorldError> {
        let ext = SnapshotExtensionsV1::from_value(&snap.extensions)
            .map_err(|e| e.to_string())?;
        self.tick = snap.world_tick;
        self.era_id = snap.era_id;
        self.community_id = snap.active_community_id;
        self.focus = snap.focus;
        self.next_seed = snap.next_seed;
        self.next_doc = snap.next_doc;
        self.biome_tags = snap.biome_tags;
        self.actors = snap
            .actors
            .into_iter()
            .map(|a| {
                let mut combat = DesktopCombatState::new(
                    a.weapon_class_id.unwrap_or_else(|| "stone_knife".into()),
                );
                combat.block_held = a.block_held;
                Actor {
                    label: a.label,
                    profile: a.profile,
                    body: a.body,
                    combat,
                    is_player: a.is_player,
                    shield_class_id: a.shield_class_id,
                    armor_class_ids: a.armor_class_ids,
                    bag: a.inventory,
                }
            })
            .collect();
        if self.focus >= self.actors.len() && !self.actors.is_empty() {
            self.focus = 0;
        }
        let mut ext_note = "no extensions".to_string();
        if let Some(e) = ext {
            if let Some(s) = e.stocks {
                self.stocks = s;
            }
            if let Some(l) = e.ledger {
                self.ledger = l;
            }
            if let Some(c) = e.currency_id {
                self.currency_id = c;
            }
            if let Some(p) = e.places {
                self.places = p;
            }
            if let Some(t) = e.treasuries {
                self.treasuries = t;
            }
            if let Some(c) = e.calendar {
                self.calendar = c;
            }
            if let Some(c) = e.contracts {
                self.contracts = c;
            }
            if let Some(c) = e.conflicts {
                self.conflicts = c;
            }
            if let Some(a) = e.archive {
                self.archive = a;
            }
            if let Some(s) = e.social {
                self.social = s;
            }
            if let Some(s) = e.standings {
                self.standings = s;
            }
            if let Some(c) = e.cohesion {
                self.cohesion = c;
            }
            if let Some(d) = e.densities {
                self.densities = d;
            } else {
                self.rebalance_ecosystem();
            }
            ext_note = format!("extensions v{}", e.snapshot_extensions_version);
        } else {
            self.rebalance_ecosystem();
        }
        self.rederive_climate();
        Ok(format!(
            "loaded snapshot tick={} actors={} community={} focus={} ({})",
            self.tick,
            self.actors.len(),
            self.community_id,
            self.focus,
            ext_note
        ))
    }

    /// Kit API coverage matrix for this host (development checklist).
    pub fn coverage_report() -> &'static str {
        COVERAGE
    }
}

const COVERAGE: &str = r#"kit_sandbox × chronicle-kit coverage

WIRED (exercise via commands)
  mint_arrival / mint_background / spawn     mint arrival|job|demo
  occupation influence prior                 balance influence · sample · mint influence
  residency traveler→resident                settle · community
  derive_community_context + density         climate · density · community
  body apply/tick / eat / rest               tick · eat · rest · swing
  practice_skill / record_skill_use          practice
  learn_skill / mentor pass                  learn · mentor
  enter_apprentice / advance_occupation      apprentice · advance
  atrophy_unused_skills                      atrophy
  balance_ecosystem / hunt yields            biome · eco · swing animal:
  may_engage (never skill-gate)              swing (blank ok)
  desktop→resolve_strike (XR-shared)         equip · block · swing
  can_use / use_requirement_for_item         probe
  stockpile / craft / find_crafters          stock · craft · crafters · recipes
  economy_health / era_transition            economy · era
  passport export / import                   passport · passport import
  skill documents + §7 quality/forgery       inscribe · forge · inspect · study
  archive access deposit/withdraw            archive · institution by era + standing
  NPC community defense                      defend · defend resolve
  optional standing + cohesion               social on|off · standing · cohesion · scenario fractured
  multi-community climate + treasury         climates · tax · tribute · seats · seatseek
  world snapshot v1 + extensions v1          snapshot export|import (core + economy bag)
  inventory bag v1                           bag · give · bag tax
  calendar / seasons v1                      date · day · season · tick (crop/hunt/campaign)
  place graph v1                             places · path · go (place_id ≡ community)
  contracts v1                               contract debt|delivery|tribute|fulfill|breach
  people-conflict v1                         conflict harm|theft|insult|breach · feuds

HOST-ONLY (not kit core — stay here or in XR/desktop hosts)
  weapon/armor feel, MKB chords, mesh, UI

DEFERRED (kit later or never)
  multipass combat tables, FFI, netcode, dialogue

Round-out rule: new kit API → HostWorld method + command + coverage line + test.
"#;

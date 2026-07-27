//! Devui application state and chronicle-kit side effects.

use crate::dialogue::{ChoiceAction, TalkSession};
use chronicle_join::{
    can_use_with_pack, derive_tech_flags, resolve_food, spawn, ContextDeriveConfig, ContextPack,
    ContextState, FoodPack, SkillReq, SpawnConfig, TechAccess, UseRequirement, BodyTemplatePack,
};
use crossterm::event::KeyCode;
use era_skills::{
    atrophy_unused_skills, derive_heritage, mint, mint_with_heritage, practice_skill,
    simulate_lineage, AtrophyConfig, ContentPack, GrowthConfig, MintConstraints, Profile, Rank,
};
use vital_graph::{Action, BodyState, OngoingEffect};

/// Navigation surface.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    MainMenu,
    Party,
    MintMenu,
    Profile,
    Context,
    Body,
    Actions,
    Skills,
    TalkPick,
    Talk,
    Check,
    World,
    Log,
}

/// One living agent in the dev “party / village sample”.
#[derive(Clone)]
pub struct Agent {
    pub label: String,
    pub profile: Profile,
    pub body: BodyState,
    pub is_player: bool,
}

pub struct App {
    pub pack: ContentPack,
    pub templates: BodyTemplatePack,
    pub foods: FoodPack,
    pub contexts: ContextPack,
    pub screen: Screen,
    pub menu_idx: usize,
    /// Index of “focused” agent (You / selected NPC).
    pub focus: usize,
    pub party: Vec<Agent>,
    pub context: ContextState,
    pub world_tick: u64,
    pub log: Vec<String>,
    pub status: String,
    pub seed_input: u64,
    pub era_idx: usize,
    pub occ_idx: usize,
    pub force_occ: bool,
    pub use_heritage: bool,
    pub talk: Option<TalkSession>,
    pub growth: GrowthConfig,
    pub quit: bool,
}

impl App {
    pub fn new(data: std::path::PathBuf) -> Result<Self, String> {
        let pack = ContentPack::load_dir(&data).map_err(|e| e.to_string())?;
        let templates =
            BodyTemplatePack::load_dir(data.join("body_templates")).map_err(|e| e.to_string())?;
        let foods = FoodPack::load_dir(data.join("foods")).map_err(|e| e.to_string())?;
        let contexts =
            ContextPack::load_dir(data.join("contexts")).map_err(|e| e.to_string())?;
        let context = contexts
            .get("ctx_neo_village")
            .cloned()
            .unwrap_or_else(|| ContextState::new("ctx_empty"));
        Ok(Self {
            pack,
            templates,
            foods,
            contexts,
            screen: Screen::Title,
            menu_idx: 0,
            focus: 0,
            party: Vec::new(),
            context,
            world_tick: 0,
            log: vec![
                "CHRONICLE DEVUI — full playground (not a ship build)".into(),
                "Mint a party · talk stubs · practice · atrophy · re-derive".into(),
            ],
            status: "Press Enter".into(),
            seed_input: 42,
            era_idx: 0,
            occ_idx: 0,
            force_occ: false,
            use_heritage: false,
            talk: None,
            growth: GrowthConfig::default(),
            quit: false,
        })
    }

    pub fn push_log(&mut self, s: impl Into<String>) {
        self.log.push(s.into());
        if self.log.len() > 80 {
            self.log.drain(0..self.log.len() - 80);
        }
    }

    pub fn era_id(&self) -> &'static str {
        if self.era_idx == 0 {
            "NEO"
        } else {
            "BRZ"
        }
    }

    pub fn occupations_for_era(&self) -> Vec<String> {
        self.pack
            .occupation_ids_for_era(self.era_id())
            .map(|s| s.to_string())
            .collect()
    }

    pub fn player(&self) -> Option<&Agent> {
        self.party.iter().find(|a| a.is_player)
    }

    pub fn focused(&self) -> Option<&Agent> {
        self.party.get(self.focus)
    }

    pub fn focused_mut(&mut self) -> Option<&mut Agent> {
        self.party.get_mut(self.focus)
    }

    pub fn main_items(&self) -> Vec<&'static str> {
        vec![
            "PARTY / focus",
            "MINT agent",
            "TALK (stub dialogue)",
            "PROFILE sheet",
            "CONTEXT majority floor",
            "BODY vitals",
            "ACTIONS apply / tick",
            "SKILLS practice / atrophy",
            "CHECK can_use probes",
            "WORLD load / re-derive",
            "SEED village (5 NPCs)",
            "LOG",
            "QUIT",
        ]
    }

    pub fn mint_items(&self) -> Vec<String> {
        let occs = self.occupations_for_era();
        let occ_label = if self.force_occ {
            occs.get(self.occ_idx)
                .map(|s| s.as_str())
                .unwrap_or("?")
        } else {
            "(random eligible)"
        };
        vec![
            format!("Era: {}  (←→)", self.era_id()),
            format!("Seed: {}  (+/-)", self.seed_input),
            format!(
                "Occupation: {}  (←→ job, F force={})",
                short_job(occ_label),
                self.force_occ
            ),
            format!(
                "Heritage mint: {}  (H toggle; needs parent in party)",
                if self.use_heritage { "ON" } else { "OFF" }
            ),
            "DO MINT + SPAWN (as YOU if empty)".into(),
            "DO MINT NPC into party".into(),
            "Back".into(),
        ]
    }

    pub fn world_items(&self) -> Vec<&'static str> {
        vec![
            "Load ctx_neo_village",
            "Load ctx_bronze_town",
            "Load ctx_pre_internet_industrial",
            "Re-derive from whole PARTY (80%)",
            "Re-derive from focus only (100%)",
            "World clock +100",
            "World clock +1000",
            "Back",
        ]
    }

    pub fn action_items(&self) -> Vec<&'static str> {
        vec![
            "Eat food_grain (focus)",
            "TakeDamage 10",
            "Heal 5",
            "SpendStamina 8",
            "Rest",
            "StartEffect bleed",
            "CancelEffect bleed",
            "Tick x1",
            "Tick x10",
            "Tick party x1",
            "Back",
        ]
    }

    pub fn skill_items(&self) -> Vec<String> {
        let mut v = vec![
            "Practice FIRST skill (growth)".into(),
            "Atrophy pass idle=50".into(),
            "Atrophy pass idle=1 (harsh)".into(),
            "Atrophy WHOLE party idle=50".into(),
            "Back".into(),
        ];
        if let Some(a) = self.focused() {
            for (i, s) in a.profile.skill_ids.iter().take(14).enumerate() {
                let rank = a
                    .profile
                    .skill_ranks
                    .get(s)
                    .map(|r| format!("{r:?}"))
                    .unwrap_or_else(|| "?".into());
                let prac = a.profile.skill_practice.get(s).copied().unwrap_or(0);
                let last = a.profile.skill_last_used.get(s).copied().unwrap_or(0);
                v.insert(
                    v.len() - 1,
                    format!(
                        "Use [{i}] {} ({rank}) prac={prac}/{} last={last}",
                        short_skill(s),
                        self.growth.uses_per_promotion
                    ),
                );
            }
        }
        v
    }

    pub fn check_items(&self) -> Vec<&'static str> {
        vec![
            "Probe: bronze_spear (need tech + skill)",
            "Probe: grain food skill",
            "Probe: frontier personal unlock path",
            "List focus unlocks_tech",
            "Back",
        ]
    }

    pub fn party_items(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .party
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let mark = if i == self.focus { "▶" } else { " " };
                let you = if a.is_player { "YOU" } else { "NPC" };
                format!(
                    "{mark} [{you}] {}  {}  HP{:.0}",
                    a.label,
                    short_job(&a.profile.occupation_id),
                    a.body.channels.health
                )
            })
            .collect();
        if v.is_empty() {
            v.push("(empty — mint first)".into());
        }
        v.push("Back".into());
        v
    }

    pub fn talk_pick_items(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .party
            .iter()
            .enumerate()
            .filter(|(_, a)| !a.is_player)
            .map(|(i, a)| {
                format!(
                    "{} · {}  [party {i}]",
                    a.label,
                    short_job(&a.profile.occupation_id)
                )
            })
            .collect();
        if v.is_empty() {
            v.push("(no NPCs — SEED village or mint NPC)".into());
        }
        v.push("Back".into());
        v
    }

    fn constraints(&self) -> MintConstraints {
        let occupation_id = if self.force_occ {
            self.occupations_for_era().get(self.occ_idx).cloned()
        } else {
            None
        };
        MintConstraints {
            occupation_id,
            ..Default::default()
        }
    }

    fn spawn_profile(&self, profile: &Profile, seed: u64) -> Result<BodyState, String> {
        spawn(
            &self.templates,
            profile,
            &SpawnConfig {
                template_id: "humanoid_default".into(),
                vital_seed: Some(seed),
            },
        )
        .map(|s| s.body)
        .map_err(|e| e.to_string())
    }

    pub fn do_mint(&mut self, as_npc: bool) {
        let era = self.era_id().to_string();
        let seed = self.seed_input;
        let constraints = self.constraints();

        let result = if self.use_heritage {
            let parent = self.party.iter().find(|a| a.is_player).or(self.party.first());
            match parent {
                Some(p) => {
                    let h = derive_heritage(&p.profile, seed ^ 0xA11CE, 0.65, 0.55);
                    mint_with_heritage(&self.pack, &era, seed, &constraints, Some(&h))
                }
                None => {
                    // synthetic lineage when no parent
                    match simulate_lineage(
                        &self.pack,
                        &era,
                        seed ^ 0x9E37,
                        2,
                        &constraints,
                        0.65,
                        0.55,
                    ) {
                        Ok((_profile, h)) => {
                            mint_with_heritage(&self.pack, &era, seed, &constraints, Some(&h))
                        }
                        Err(e) => Err(e),
                    }
                }
            }
        } else {
            mint(&self.pack, &era, seed, &constraints)
        };

        match result {
            Ok(profile) => match self.spawn_profile(&profile, seed) {
                Ok(body) => {
                    let is_player = !as_npc && self.player().is_none();
                    let label = if is_player {
                        "You".into()
                    } else {
                        format!("NPC-{}", self.party.len() + 1)
                    };
                    self.push_log(format!(
                        "MINT {} seed={} → {} ({})",
                        era, seed, profile.occupation_id, label
                    ));
                    if is_player {
                        self.focus = self.party.len();
                    }
                    self.party.push(Agent {
                        label,
                        profile,
                        body,
                        is_player,
                    });
                    self.seed_input = self.seed_input.saturating_add(1);
                    self.status = "Minted + spawned".into();
                }
                Err(e) => {
                    self.status = format!("spawn err: {e}");
                    self.push_log(self.status.clone());
                }
            },
            Err(e) => {
                self.status = format!("mint err: {e}");
                self.push_log(self.status.clone());
            }
        }
    }

    pub fn seed_village(&mut self) {
        let base = self.seed_input;
        // Player
        if self.player().is_none() {
            self.force_occ = false;
            self.use_heritage = false;
            self.seed_input = base;
            self.do_mint(false);
        }
        // 4 NPCs with forced jobs cycling
        let occs = self.occupations_for_era();
        self.force_occ = true;
        for (i, step) in [1u64, 2, 3, 4].into_iter().enumerate() {
            if occs.is_empty() {
                break;
            }
            self.occ_idx = (i * 2) % occs.len();
            self.seed_input = base.saturating_add(step * 17);
            self.do_mint(true);
        }
        self.force_occ = false;
        self.seed_input = base.saturating_add(100);
        // Context sample from party
        self.rederive_party(0.80);
        self.status = format!("Village seeded ({} agents)", self.party.len());
        self.push_log(self.status.clone());
    }

    pub fn rederive_party(&mut self, min_fraction: f64) {
        if self.party.is_empty() {
            self.status = "Empty party".into();
            return;
        }
        let profiles: Vec<&Profile> = self.party.iter().map(|a| &a.profile).collect();
        let flags = derive_tech_flags(
            &self.pack,
            &profiles,
            &ContextDeriveConfig { min_fraction },
        );
        self.context.id = format!("ctx_party_{}", self.party.len());
        self.context.era_id = self.party.first().map(|a| a.profile.era_id.clone());
        self.context.set_tech_flags(flags.clone());
        self.push_log(format!(
            "RE-DERIVE n={} frac={min_fraction:.2} → {} techs",
            self.party.len(),
            flags.len()
        ));
        self.status = format!("{} tech flags from party", flags.len());
    }

    pub fn rederive_focus(&mut self) {
        let (era_id, flags) = {
            let Some(a) = self.focused() else {
                self.status = "No focus".into();
                return;
            };
            let flags = derive_tech_flags(
                &self.pack,
                &[&a.profile],
                &ContextDeriveConfig {
                    min_fraction: 1.0,
                },
            );
            (a.profile.era_id.clone(), flags)
        };
        self.context.id = "ctx_from_focus".into();
        self.context.era_id = Some(era_id);
        let n = flags.len();
        self.context.set_tech_flags(flags);
        self.push_log(format!("RE-DERIVE focus → {n} techs"));
        self.status = format!("{n} techs (1-agent)");
    }

    fn with_focus_body<F: FnOnce(&mut BodyState) -> Result<(), String>>(&mut self, f: F) {
        match self.focused_mut() {
            None => self.status = "No focus — mint first".into(),
            Some(a) => match f(&mut a.body) {
                Ok(()) => self.status = "OK".into(),
                Err(e) => {
                    self.status = e.clone();
                    self.push_log(e);
                }
            },
        }
    }

    fn practice_on(agent: &mut Agent, skill: &str, tick: u64, growth: &GrowthConfig) -> String {
        match practice_skill(&mut agent.profile, skill, tick, growth) {
            Some(ev) => format!("GROWTH {ev:?}"),
            None => format!("practiced {} @ t={tick}", short_skill(skill)),
        }
    }

    pub fn open_talk(&mut self, party_idx: usize) {
        let npc = match self.party.get(party_idx) {
            Some(a) if !a.is_player => a.clone(),
            _ => {
                self.status = "Pick an NPC".into();
                return;
            }
        };
        let player = self.player().map(|a| a.profile.clone());
        let body = self.player().map(|a| a.body.clone());
        let session = TalkSession::open(
            &self.pack,
            player.as_ref(),
            body.as_ref(),
            &npc.profile,
            party_idx,
            &self.context,
            self.world_tick,
        );
        self.push_log(format!("TALK → {}", session.speaker));
        self.talk = Some(session);
        self.screen = Screen::Talk;
        self.menu_idx = 0;
        self.status = "↑↓ choices · Enter".into();
    }

    fn apply_dialogue_action(&mut self, action: ChoiceAction) {
        match action {
            ChoiceAction::Jump(_) => {}
            ChoiceAction::End => {
                self.talk = None;
                self.screen = Screen::MainMenu;
                self.menu_idx = 0;
                self.status = "Conversation ended".into();
            }
            ChoiceAction::PracticeTrade => {
                // Player and NPC practice a shared skill if possible
                let tick = self.world_tick;
                let growth = self.growth.clone();
                let shared = {
                    let player = self.player().map(|a| a.profile.skill_ids.clone());
                    let npc_idx = self.talk.as_ref().map(|t| t.party_idx);
                    match (player, npc_idx.and_then(|i| self.party.get(i))) {
                        (Some(ps), Some(npc)) => ps
                            .into_iter()
                            .find(|s| npc.profile.skill_ids.iter().any(|n| n == s)),
                        _ => None,
                    }
                };
                let skill = shared.or_else(|| {
                    self.player()
                        .and_then(|a| a.profile.skill_ids.first().cloned())
                });
                if let Some(skill) = skill {
                    if let Some(p) = self.party.iter_mut().find(|a| a.is_player) {
                        let msg = Self::practice_on(p, &skill, tick, &growth);
                        self.push_log(format!("you: {msg}"));
                    }
                    if let Some(idx) = self.talk.as_ref().map(|t| t.party_idx) {
                        if let Some(n) = self.party.get_mut(idx) {
                            let msg = Self::practice_on(n, &skill, tick, &growth);
                            self.push_log(format!("npc: {msg}"));
                        }
                    }
                    self.status = format!("Practiced {}", short_skill(&skill));
                } else {
                    self.status = "No skill to practice".into();
                }
            }
            ChoiceAction::NpcPractices => {
                let tick = self.world_tick;
                let growth = self.growth.clone();
                if let Some(idx) = self.talk.as_ref().map(|t| t.party_idx) {
                    if let Some(n) = self.party.get_mut(idx) {
                        if let Some(skill) = n.profile.skill_ids.first().cloned() {
                            let msg = Self::practice_on(n, &skill, tick, &growth);
                            self.push_log(format!("npc: {msg}"));
                            self.status = msg;
                        }
                    }
                }
            }
            ChoiceAction::OfferGrain => {
                match resolve_food(&self.foods, "food_grain") {
                    Ok(act) => {
                        if let Some(p) = self.party.iter_mut().find(|a| a.is_player) {
                            match p.body.apply(&act) {
                                Ok(()) => {
                                    self.push_log("Offered grain — you eat too (dev stub)");
                                    self.status = "Grain applied to YOU".into();
                                }
                                Err(e) => self.status = e.to_string(),
                            }
                        } else {
                            self.status = "No player body".into();
                        }
                    }
                    Err(e) => self.status = e.to_string(),
                }
            }
            ChoiceAction::ProbeBronzeSpear => {
                let idx = self.talk.as_ref().map(|t| t.party_idx);
                if let Some(i) = idx {
                    if let Some(npc) = self.party.get(i) {
                        let req = bronze_spear_req();
                        let out = can_use_with_pack(
                            &npc.profile,
                            &self.context,
                            &req,
                            Some(&self.pack),
                        );
                        self.push_log(format!("NPC bronze_spear can_use: {out:?}"));
                        self.status = format!("{out:?}");
                    }
                }
            }
        }
        // End talk if session exhausted
        if let Some(t) = &self.talk {
            if t.at_end() {
                self.talk = None;
                self.screen = Screen::MainMenu;
                self.menu_idx = 0;
            }
        }
    }

    pub fn run_check(&mut self, which: usize) {
        let Some(a) = self.focused() else {
            self.status = "No focus".into();
            return;
        };
        match which {
            0 => {
                let out = can_use_with_pack(
                    &a.profile,
                    &self.context,
                    &bronze_spear_req(),
                    Some(&self.pack),
                );
                self.push_log(format!("check bronze_spear: {out:?}"));
                self.status = format!("{out:?}");
            }
            1 => {
                let req = UseRequirement {
                    id: "dev_grain".into(),
                    required_tech: vec![],
                    tech_access: TechAccess::RequireContext,
                    required_item_classes: vec!["grain".into()],
                    required_skills: vec![],
                    frontier_effectiveness_bonus: 1.0,
                };
                let out = can_use_with_pack(&a.profile, &self.context, &req, Some(&self.pack));
                self.push_log(format!("check grain item: {out:?}"));
                self.status = format!("{out:?}");
            }
            2 => {
                if let Some(skill) = a.profile.skill_ids.first() {
                    let techs = self.pack.techs_for_skill(skill);
                    let req = UseRequirement {
                        id: "dev_frontier".into(),
                        required_tech: techs.iter().take(1).cloned().collect(),
                        tech_access: TechAccess::ContextOrPersonalUnlock,
                        required_item_classes: vec![],
                        required_skills: vec![SkillReq::new(skill, Rank::Basic)],
                        frontier_effectiveness_bonus: 1.15,
                    };
                    let out =
                        can_use_with_pack(&a.profile, &self.context, &req, Some(&self.pack));
                    self.push_log(format!("frontier probe {skill}: {out:?}"));
                    self.status = format!("{out:?}");
                }
            }
            3 => {
                let mut unlocks = Vec::new();
                for s in &a.profile.skill_ids {
                    for t in self.pack.techs_for_skill(s) {
                        if !unlocks.contains(t) {
                            unlocks.push(t.clone());
                        }
                    }
                }
                unlocks.sort();
                self.push_log(format!("unlocks: {}", unlocks.join(", ")));
                self.status = format!("{} tech unlocks", unlocks.len());
            }
            _ => {}
        }
    }

    pub fn on_enter(&mut self) {
        match self.screen {
            Screen::Title => {
                self.screen = Screen::MainMenu;
                self.menu_idx = 0;
            }
            Screen::MainMenu => {
                let items = self.main_items();
                match self.menu_idx.min(items.len().saturating_sub(1)) {
                    0 => {
                        self.screen = Screen::Party;
                        self.menu_idx = 0;
                    }
                    1 => {
                        self.screen = Screen::MintMenu;
                        self.menu_idx = 0;
                    }
                    2 => {
                        self.screen = Screen::TalkPick;
                        self.menu_idx = 0;
                    }
                    3 => self.screen = Screen::Profile,
                    4 => self.screen = Screen::Context,
                    5 => self.screen = Screen::Body,
                    6 => {
                        self.screen = Screen::Actions;
                        self.menu_idx = 0;
                    }
                    7 => {
                        self.screen = Screen::Skills;
                        self.menu_idx = 0;
                    }
                    8 => {
                        self.screen = Screen::Check;
                        self.menu_idx = 0;
                    }
                    9 => {
                        self.screen = Screen::World;
                        self.menu_idx = 0;
                    }
                    10 => self.seed_village(),
                    11 => self.screen = Screen::Log,
                    12 => self.quit = true,
                    _ => {}
                }
            }
            Screen::Party => {
                let items = self.party_items();
                let i = self.menu_idx.min(items.len().saturating_sub(1));
                if i == items.len() - 1 || self.party.is_empty() {
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 0;
                } else {
                    self.focus = i;
                    self.status = format!("Focus → {}", self.party[i].label);
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 0;
                }
            }
            Screen::MintMenu => {
                let n = self.mint_items().len();
                match self.menu_idx.min(n.saturating_sub(1)) {
                    0 => self.era_idx = 1 - self.era_idx,
                    1 => {}
                    2 => {
                        self.force_occ = !self.force_occ;
                        self.status = format!("force_occ={}", self.force_occ);
                    }
                    3 => {
                        self.use_heritage = !self.use_heritage;
                        self.status = format!("heritage={}", self.use_heritage);
                    }
                    4 => self.do_mint(false),
                    5 => self.do_mint(true),
                    6 => {
                        self.screen = Screen::MainMenu;
                        self.menu_idx = 0;
                    }
                    _ => {}
                }
            }
            Screen::World => {
                let items = self.world_items();
                let i = self.menu_idx.min(items.len().saturating_sub(1));
                if i == items.len() - 1 {
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 0;
                    return;
                }
                match i {
                    0 => self.load_ctx("ctx_neo_village"),
                    1 => self.load_ctx("ctx_bronze_town"),
                    2 => self.load_ctx("ctx_pre_internet_industrial"),
                    3 => self.rederive_party(0.80),
                    4 => self.rederive_focus(),
                    5 => {
                        self.world_tick = self.world_tick.saturating_add(100);
                        self.status = format!("t={}", self.world_tick);
                    }
                    6 => {
                        self.world_tick = self.world_tick.saturating_add(1000);
                        self.status = format!("t={}", self.world_tick);
                    }
                    _ => {}
                }
            }
            Screen::Actions => self.handle_actions_enter(),
            Screen::Skills => self.handle_skills_enter(),
            Screen::Check => {
                let items = self.check_items();
                let i = self.menu_idx.min(items.len().saturating_sub(1));
                if i == items.len() - 1 {
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 0;
                } else {
                    self.run_check(i);
                }
            }
            Screen::TalkPick => {
                let npcs: Vec<usize> = self
                    .party
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| !a.is_player)
                    .map(|(i, _)| i)
                    .collect();
                let items = self.talk_pick_items();
                let i = self.menu_idx.min(items.len().saturating_sub(1));
                if i >= items.len().saturating_sub(1) || npcs.is_empty() {
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 0;
                } else if let Some(&pi) = npcs.get(i) {
                    self.open_talk(pi);
                }
            }
            Screen::Talk => {
                if let Some(mut session) = self.talk.take() {
                    // Apply choice index from menu
                    session.choice_idx = self.menu_idx;
                    if let Some(action) = session.confirm() {
                        self.talk = if session.at_end()
                            || matches!(action, ChoiceAction::End)
                        {
                            None
                        } else {
                            Some(session)
                        };
                        self.apply_dialogue_action(action);
                        if self.talk.is_some() {
                            self.menu_idx = 0;
                        }
                    } else {
                        self.talk = Some(session);
                        self.menu_idx = 0;
                    }
                }
            }
            Screen::Profile | Screen::Context | Screen::Body | Screen::Log => {
                self.screen = Screen::MainMenu;
                self.menu_idx = 0;
            }
        }
    }

    fn load_ctx(&mut self, id: &str) {
        if let Some(c) = self.contexts.get(id) {
            self.context = c.clone();
            self.status = format!("Loaded {id}");
            self.push_log(self.status.clone());
        } else {
            self.status = format!("missing {id}");
        }
    }

    fn handle_actions_enter(&mut self) {
        let items = self.action_items();
        let i = self.menu_idx.min(items.len().saturating_sub(1));
        if i == items.len() - 1 {
            self.screen = Screen::MainMenu;
            self.menu_idx = 0;
            return;
        }
        match i {
            0 => match resolve_food(&self.foods, "food_grain") {
                Ok(a) => self.with_focus_body(|b| b.apply(&a).map_err(|e| e.to_string())),
                Err(e) => {
                    self.status = e.to_string();
                    self.push_log(self.status.clone());
                }
            },
            1 => self.with_focus_body(|b| {
                b.apply(&Action::TakeDamage { amount: 10.0 })
                    .map_err(|e| e.to_string())
            }),
            2 => self.with_focus_body(|b| {
                b.apply(&Action::Heal { amount: 5.0 })
                    .map_err(|e| e.to_string())
            }),
            3 => self.with_focus_body(|b| {
                b.apply(&Action::SpendStamina { amount: 8.0 })
                    .map_err(|e| e.to_string())
            }),
            4 => self.with_focus_body(|b| {
                b.apply(&Action::Rest {
                    fatigue_relief: 3.0,
                    stamina_gain: 5.0,
                })
                .map_err(|e| e.to_string())
            }),
            5 => self.with_focus_body(|b| {
                b.apply(&Action::StartEffect {
                    effect: OngoingEffect::health_over_time("bleed", 5, -2.0),
                })
                .map_err(|e| e.to_string())
            }),
            6 => self.with_focus_body(|b| {
                b.apply(&Action::CancelEffect {
                    id: "bleed".into(),
                })
                .map_err(|e| e.to_string())
            }),
            7 => {
                self.with_focus_body(|b| b.tick(1).map_err(|e| e.to_string()));
                self.world_tick = self.world_tick.saturating_add(1);
            }
            8 => {
                self.with_focus_body(|b| b.tick(10).map_err(|e| e.to_string()));
                self.world_tick = self.world_tick.saturating_add(10);
            }
            9 => {
                for a in &mut self.party {
                    let _ = a.body.tick(1);
                }
                self.world_tick = self.world_tick.saturating_add(1);
                self.status = "Party ticked x1".into();
            }
            _ => {}
        }
        if let Some(a) = self.focused() {
            self.push_log(format!(
                "{} HP{:.0} ST{:.0} HU{:.0} fx={} t={}",
                a.label,
                a.body.channels.health,
                a.body.channels.stamina,
                a.body.channels.hunger,
                a.body.effects.len(),
                a.body.tick
            ));
        }
    }

    fn handle_skills_enter(&mut self) {
        let items = self.skill_items();
        let i = self.menu_idx.min(items.len().saturating_sub(1));
        if i == items.len() - 1 {
            self.screen = Screen::MainMenu;
            self.menu_idx = 0;
            return;
        }
        let tick = self.world_tick;
        let growth = self.growth.clone();
        match i {
            0 => {
                if let Some(a) = self.focused_mut() {
                    if let Some(s) = a.profile.skill_ids.first().cloned() {
                        let msg = Self::practice_on(a, &s, tick, &growth);
                        self.status = msg.clone();
                        self.push_log(msg);
                    }
                }
            }
            1 => {
                if let Some(a) = self.focused_mut() {
                    let ev =
                        atrophy_unused_skills(&mut a.profile, tick, &AtrophyConfig { idle_ticks: 50 });
                    self.status = format!("Atrophy: {} events", ev.len());
                    self.push_log(self.status.clone());
                    for e in ev.iter().take(6) {
                        self.push_log(format!("  {e:?}"));
                    }
                }
            }
            2 => {
                if let Some(a) = self.focused_mut() {
                    let ev =
                        atrophy_unused_skills(&mut a.profile, tick, &AtrophyConfig { idle_ticks: 1 });
                    self.status = format!("Harsh: {} events", ev.len());
                    self.push_log(self.status.clone());
                }
            }
            3 => {
                let mut total = 0;
                for a in &mut self.party {
                    let ev = atrophy_unused_skills(
                        &mut a.profile,
                        tick,
                        &AtrophyConfig { idle_ticks: 50 },
                    );
                    total += ev.len();
                }
                self.status = format!("Party atrophy events: {total}");
                self.push_log(self.status.clone());
            }
            n if n >= 4 => {
                let si = n - 4;
                let skill = self
                    .focused()
                    .and_then(|a| a.profile.skill_ids.get(si).cloned());
                if let (Some(s), Some(a)) = (skill, self.focused_mut()) {
                    let msg = Self::practice_on(a, &s, tick, &growth);
                    // can_use probe for skill tech
                    let techs: Vec<String> = {
                        // re-borrow pack after mut
                        Vec::new()
                    };
                    let _ = techs;
                    self.status = msg.clone();
                    self.push_log(msg);
                }
                // frontier probe after practice
                if let Some(a) = self.focused() {
                    if let Some(s) = a.profile.skill_ids.get(si) {
                        let tech = self.pack.techs_for_skill(s).first().cloned();
                        if let Some(t) = tech {
                            let req = UseRequirement {
                                id: "dev_probe".into(),
                                required_tech: vec![t],
                                tech_access: TechAccess::ContextOrPersonalUnlock,
                                required_item_classes: vec![],
                                required_skills: vec![SkillReq::new(s, Rank::Basic)],
                                frontier_effectiveness_bonus: 1.15,
                            };
                            let out = can_use_with_pack(
                                &a.profile,
                                &self.context,
                                &req,
                                Some(&self.pack),
                            );
                            self.push_log(format!("can_use: {out:?}"));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn on_key(&mut self, code: KeyCode) -> bool {
        if self.quit {
            return false;
        }
        match code {
            KeyCode::Char('q') | KeyCode::Char('Q')
                if matches!(self.screen, Screen::MainMenu | Screen::Title) =>
            {
                return false;
            }
            KeyCode::Esc => match self.screen {
                Screen::Title | Screen::MainMenu => return false,
                Screen::Talk => {
                    self.talk = None;
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 0;
                }
                _ => {
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 0;
                }
            },
            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                self.menu_idx = self.menu_idx.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                self.menu_idx = self.menu_idx.saturating_add(1);
            }
            KeyCode::Left => match self.screen {
                Screen::MintMenu if self.menu_idx == 0 => self.era_idx = 1 - self.era_idx,
                Screen::MintMenu if self.menu_idx == 2 => {
                    let n = self.occupations_for_era().len().max(1);
                    self.occ_idx = self.occ_idx.saturating_add(n - 1) % n;
                    self.force_occ = true;
                }
                _ => {}
            },
            KeyCode::Right => match self.screen {
                Screen::MintMenu if self.menu_idx == 0 => self.era_idx = 1 - self.era_idx,
                Screen::MintMenu if self.menu_idx == 2 => {
                    let n = self.occupations_for_era().len().max(1);
                    self.occ_idx = (self.occ_idx + 1) % n;
                    self.force_occ = true;
                }
                _ => {}
            },
            KeyCode::Char('h') | KeyCode::Char('H') if self.screen == Screen::MintMenu => {
                self.use_heritage = !self.use_heritage;
            }
            KeyCode::Char('f') | KeyCode::Char('F') if self.screen == Screen::MintMenu => {
                self.force_occ = !self.force_occ;
            }
            KeyCode::Char('+') | KeyCode::Char('=') if self.screen == Screen::MintMenu => {
                self.seed_input = self.seed_input.saturating_add(1);
            }
            KeyCode::Char('-') if self.screen == Screen::MintMenu => {
                self.seed_input = self.seed_input.saturating_sub(1);
            }
            KeyCode::Enter => self.on_enter(),
            _ => {}
        }
        !self.quit
    }
}

fn bronze_spear_req() -> UseRequirement {
    UseRequirement {
        id: "dev_bronze_spear".into(),
        required_tech: vec!["tech_bronze".into()],
        tech_access: TechAccess::ContextOrPersonalUnlock,
        required_item_classes: vec!["bronze_spear".into()],
        required_skills: vec![SkillReq::new("skill_bronze_weapon_smithing", Rank::Basic)],
        frontier_effectiveness_bonus: 1.15,
    }
}

pub fn short_skill(s: &str) -> &str {
    s.strip_prefix("skill_").unwrap_or(s)
}

pub fn short_job(s: &str) -> &str {
    s.strip_prefix("job_").unwrap_or(s)
}

pub fn bar(label: &str, v: f64, max: f64, width: usize) -> String {
    let n = if max <= 0.0 {
        0
    } else {
        ((v / max) * width as f64).round() as usize
    };
    let n = n.min(width);
    format!(
        "{label:4} {:3.0}│{}{}│",
        v,
        "█".repeat(n),
        "·".repeat(width.saturating_sub(n))
    )
}

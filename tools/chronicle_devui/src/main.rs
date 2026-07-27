//! Dev-only terminal UI for chronicle-kit (Game Boy Color / Pokémon menu vibes).
//!
//! **Not a shipping client.** For local inspection of mint, context, vitals, practice, atrophy.
//!
//! ```bash
//! cargo run -p chronicle_devui
//! ```
//!
//! Keys: ↑↓ move · Enter select · Esc / Q back or quit · number keys where shown.

use chronicle_join::{
    can_use_with_pack, derive_tech_flags, resolve_food, spawn, ContextDeriveConfig, ContextPack,
    ContextState, FoodPack, SkillReq, SpawnConfig, TechAccess, UseRequirement, BodyTemplatePack,
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use era_skills::{
    atrophy_unused_skills, mint, record_skill_use, AtrophyConfig, ContentPack, MintConstraints,
    Profile, Rank,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Terminal;
use std::io::{self, stdout};
use std::path::PathBuf;
use std::time::Duration;
use vital_graph::{Action, OngoingEffect};

// Game Boy Color–ish palette
const GB_BG: Color = Color::Rgb(15, 56, 15);
const GB_FG: Color = Color::Rgb(155, 188, 15);
const GB_HI: Color = Color::Rgb(139, 172, 15);
const GB_DIM: Color = Color::Rgb(48, 98, 48);
const GB_ALERT: Color = Color::Rgb(196, 160, 0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Title,
    MainMenu,
    MintMenu,
    Profile,
    Context,
    Body,
    Actions,
    Skills,
    Log,
}

struct App {
    pack: ContentPack,
    templates: BodyTemplatePack,
    foods: FoodPack,
    contexts: ContextPack,
    screen: Screen,
    menu_idx: usize,
    profile: Option<Profile>,
    body: Option<vital_graph::BodyState>,
    context: ContextState,
    world_tick: u64,
    log: Vec<String>,
    status: String,
    seed_input: u64,
    era_idx: usize, // 0 NEO 1 BRZ
}

impl App {
    fn new(data: PathBuf) -> Result<Self, String> {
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
            profile: None,
            body: None,
            context,
            world_tick: 0,
            log: vec![
                "CHRONICLE DEVUI — not a ship build".into(),
                "Inspect mint · context · body · atrophy".into(),
            ],
            status: "Press Enter".into(),
            seed_input: 42,
            era_idx: 0,
        })
    }

    fn push_log(&mut self, s: impl Into<String>) {
        self.log.push(s.into());
        if self.log.len() > 40 {
            self.log.drain(0..self.log.len() - 40);
        }
    }

    fn era_id(&self) -> &'static str {
        if self.era_idx == 0 {
            "NEO"
        } else {
            "BRZ"
        }
    }

    fn main_items(&self) -> Vec<&'static str> {
        vec![
            "MINT agent",
            "PROFILE sheet",
            "CONTEXT (majority floor)",
            "BODY vitals",
            "ACTIONS (apply / tick)",
            "SKILLS (practice / atrophy)",
            "RE-DERIVE context from agent",
            "LOG",
            "QUIT",
        ]
    }

    fn mint_items(&self) -> Vec<String> {
        vec![
            format!("Era: {}  (←→ change)", self.era_id()),
            format!("Seed: {}  (+/-)", self.seed_input),
            "DO MINT + SPAWN".into(),
            "Load sample ctx_neo_village".into(),
            "Load sample ctx_bronze_town".into(),
            "Back".into(),
        ]
    }

    fn action_items(&self) -> Vec<&'static str> {
        vec![
            "Eat food_grain",
            "TakeDamage 10",
            "Heal 5",
            "SpendStamina 8",
            "Rest",
            "StartEffect bleed (5t, -2 HP)",
            "CancelEffect bleed",
            "Tick x1",
            "Tick x10",
            "World tick +100 (clock only)",
            "Back",
        ]
    }

    fn skill_items(&self) -> Vec<String> {
        let mut v = vec![
            "Practice first skill".into(),
            "Atrophy pass (idle=50)".into(),
            "Atrophy pass (idle=1, harsh)".into(),
            "Back".into(),
        ];
        if let Some(p) = &self.profile {
            for (i, s) in p.skill_ids.iter().take(12).enumerate() {
                let rank = p
                    .skill_ranks
                    .get(s)
                    .map(|r| format!("{r:?}"))
                    .unwrap_or_else(|| "?".into());
                let last = p.skill_last_used.get(s).copied().unwrap_or(0);
                v.insert(
                    v.len() - 1,
                    format!("Use [{i}] {} ({rank}) last={last}", short_id(s)),
                );
            }
        }
        v
    }

    fn do_mint(&mut self) {
        let era = self.era_id().to_string();
        match mint(
            &self.pack,
            &era,
            self.seed_input,
            &MintConstraints::default(),
        ) {
            Ok(profile) => {
                match spawn(
                    &self.templates,
                    &profile,
                    &SpawnConfig {
                        template_id: "humanoid_default".into(),
                        vital_seed: Some(self.seed_input),
                    },
                ) {
                    Ok(spawned) => {
                        self.push_log(format!(
                            "MINT {} seed={} → {}",
                            era, self.seed_input, profile.occupation_id
                        ));
                        self.profile = Some(profile);
                        self.body = Some(spawned.body);
                        self.status = "Minted + spawned".into();
                    }
                    Err(e) => {
                        self.status = format!("spawn err: {e}");
                        self.push_log(self.status.clone());
                    }
                }
            }
            Err(e) => {
                self.status = format!("mint err: {e}");
                self.push_log(self.status.clone());
            }
        }
    }

    fn with_body<F: FnOnce(&mut vital_graph::BodyState) -> Result<(), String>>(
        &mut self,
        f: F,
    ) {
        match self.body.as_mut() {
            None => {
                self.status = "No body — mint first".into();
            }
            Some(body) => match f(body) {
                Ok(()) => self.status = "OK".into(),
                Err(e) => {
                    self.status = e;
                    self.push_log(self.status.clone());
                }
            },
        }
    }

    fn rederive_context(&mut self) {
        let Some(ref p) = self.profile else {
            self.status = "No agent — mint first".into();
            return;
        };
        // Single-agent sample: majority of {this one} → their unlocks become "floor"
        // For real servers pass full population; this is a dev sanity check.
        let flags = derive_tech_flags(
            &self.pack,
            &[p],
            &ContextDeriveConfig {
                min_fraction: 1.0, // 100% of sample (this agent)
            },
        );
        self.context.id = "ctx_from_agent".into();
        self.context.era_id = Some(p.era_id.clone());
        self.context.set_tech_flags(flags.clone());
        self.push_log(format!(
            "RE-DERIVE from agent alone → {} techs",
            flags.len()
        ));
        self.status = format!("Context now {} flags (1-agent sample)", flags.len());
    }

    fn on_enter(&mut self) {
        match self.screen {
            Screen::Title => {
                self.screen = Screen::MainMenu;
                self.menu_idx = 0;
            }
            Screen::MainMenu => {
                let items = self.main_items();
                match self.menu_idx.min(items.len().saturating_sub(1)) {
                    0 => {
                        self.screen = Screen::MintMenu;
                        self.menu_idx = 0;
                    }
                    1 => self.screen = Screen::Profile,
                    2 => self.screen = Screen::Context,
                    3 => self.screen = Screen::Body,
                    4 => {
                        self.screen = Screen::Actions;
                        self.menu_idx = 0;
                    }
                    5 => {
                        self.screen = Screen::Skills;
                        self.menu_idx = 0;
                    }
                    6 => self.rederive_context(),
                    7 => self.screen = Screen::Log,
                    8 => self.status = "__QUIT__".into(),
                    _ => {}
                }
            }
            Screen::MintMenu => {
                let n = self.mint_items().len();
                match self.menu_idx.min(n.saturating_sub(1)) {
                    0 => {
                        self.era_idx = 1 - self.era_idx;
                        self.status = format!("Era {}", self.era_id());
                    }
                    1 => {} // seed via +/- keys
                    2 => self.do_mint(),
                    3 => {
                        if let Some(c) = self.contexts.get("ctx_neo_village") {
                            self.context = c.clone();
                            self.status = "Loaded ctx_neo_village".into();
                            self.push_log(self.status.clone());
                        }
                    }
                    4 => {
                        if let Some(c) = self.contexts.get("ctx_bronze_town") {
                            self.context = c.clone();
                            self.status = "Loaded ctx_bronze_town".into();
                            self.push_log(self.status.clone());
                        }
                    }
                    5 => {
                        self.screen = Screen::MainMenu;
                        self.menu_idx = 0;
                    }
                    _ => {}
                }
            }
            Screen::Actions => {
                let items = self.action_items();
                let i = self.menu_idx.min(items.len().saturating_sub(1));
                if i == items.len() - 1 {
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 0;
                    return;
                }
                match i {
                    0 => match resolve_food(&self.foods, "food_grain") {
                        Ok(a) => self.with_body(|b| b.apply(&a).map_err(|e| e.to_string())),
                        Err(e) => {
                            self.status = e.to_string();
                            self.push_log(self.status.clone());
                        }
                    },
                    1 => self.with_body(|b| {
                        b.apply(&Action::TakeDamage { amount: 10.0 })
                            .map_err(|e| e.to_string())
                    }),
                    2 => self.with_body(|b| {
                        b.apply(&Action::Heal { amount: 5.0 })
                            .map_err(|e| e.to_string())
                    }),
                    3 => self.with_body(|b| {
                        b.apply(&Action::SpendStamina { amount: 8.0 })
                            .map_err(|e| e.to_string())
                    }),
                    4 => self.with_body(|b| {
                        b.apply(&Action::Rest {
                            fatigue_relief: 3.0,
                            stamina_gain: 5.0,
                        })
                        .map_err(|e| e.to_string())
                    }),
                    5 => self.with_body(|b| {
                        b.apply(&Action::StartEffect {
                            effect: OngoingEffect::health_over_time("bleed", 5, -2.0),
                        })
                        .map_err(|e| e.to_string())
                    }),
                    6 => self.with_body(|b| {
                        b.apply(&Action::CancelEffect {
                            id: "bleed".into(),
                        })
                        .map_err(|e| e.to_string())
                    }),
                    7 => {
                        self.with_body(|b| b.tick(1).map_err(|e| e.to_string()));
                        self.world_tick = self.world_tick.saturating_add(1);
                    }
                    8 => {
                        self.with_body(|b| b.tick(10).map_err(|e| e.to_string()));
                        self.world_tick = self.world_tick.saturating_add(10);
                    }
                    9 => {
                        self.world_tick = self.world_tick.saturating_add(100);
                        self.status = format!("world_tick={}", self.world_tick);
                    }
                    _ => {}
                }
                if let Some(b) = &self.body {
                    self.push_log(format!(
                        "HP{:.0} ST{:.0} HU{:.0} effects={} tick={}",
                        b.channels.health,
                        b.channels.stamina,
                        b.channels.hunger,
                        b.effects.len(),
                        b.tick
                    ));
                }
            }
            Screen::Skills => {
                let items = self.skill_items();
                let i = self.menu_idx.min(items.len().saturating_sub(1));
                if i == items.len() - 1 {
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 0;
                    return;
                }
                match i {
                    0 => {
                        if let Some(p) = self.profile.as_mut() {
                            if let Some(s) = p.skill_ids.first().cloned() {
                                record_skill_use(p, &s, self.world_tick);
                                self.status = format!("Practiced {s} @ {}", self.world_tick);
                                self.push_log(self.status.clone());
                            }
                        }
                    }
                    1 => {
                        if let Some(p) = self.profile.as_mut() {
                            let ev = atrophy_unused_skills(
                                p,
                                self.world_tick,
                                &AtrophyConfig { idle_ticks: 50 },
                            );
                            self.status = format!("Atrophy: {} events", ev.len());
                            self.push_log(self.status.clone());
                            for e in ev.iter().take(5) {
                                self.push_log(format!("  {e:?}"));
                            }
                        }
                    }
                    2 => {
                        if let Some(p) = self.profile.as_mut() {
                            let ev = atrophy_unused_skills(
                                p,
                                self.world_tick,
                                &AtrophyConfig { idle_ticks: 1 },
                            );
                            self.status = format!("Harsh atrophy: {} events", ev.len());
                            self.push_log(self.status.clone());
                        }
                    }
                    n if n >= 3 => {
                        // practice skill by index n-3
                        let si = n - 3;
                        if let Some(p) = self.profile.as_mut() {
                            if let Some(s) = p.skill_ids.get(si).cloned() {
                                record_skill_use(p, &s, self.world_tick);
                                // demo frontier check if bronze
                                let req = UseRequirement {
                                    id: "dev_probe".into(),
                                    required_tech: self
                                        .pack
                                        .techs_for_skill(&s)
                                        .first()
                                        .cloned()
                                        .into_iter()
                                        .collect(),
                                    tech_access: TechAccess::ContextOrPersonalUnlock,
                                    required_item_classes: vec![],
                                    required_skills: vec![SkillReq::new(&s, Rank::Basic)],
                                    frontier_effectiveness_bonus: 1.15,
                                };
                                if !req.required_tech.is_empty() {
                                    let out = can_use_with_pack(
                                        p,
                                        &self.context,
                                        &req,
                                        Some(&self.pack),
                                    );
                                    self.push_log(format!("can_use {s}: {out:?}"));
                                }
                                self.status = format!("Used {} @ t={}", short_id(&s), self.world_tick);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Screen::Profile | Screen::Context | Screen::Body | Screen::Log => {
                self.screen = Screen::MainMenu;
                self.menu_idx = 0;
            }
        }
    }

    fn on_key(&mut self, code: KeyCode) -> bool {
        if self.status == "__QUIT__" {
            return false;
        }
        match code {
            KeyCode::Char('q') | KeyCode::Char('Q') if self.screen == Screen::MainMenu => {
                return false;
            }
            KeyCode::Esc => match self.screen {
                Screen::Title | Screen::MainMenu => return false,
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
            KeyCode::Left if self.screen == Screen::MintMenu && self.menu_idx == 0 => {
                self.era_idx = 1 - self.era_idx;
            }
            KeyCode::Right if self.screen == Screen::MintMenu && self.menu_idx == 0 => {
                self.era_idx = 1 - self.era_idx;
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
        true
    }
}

fn short_id(s: &str) -> &str {
    s.strip_prefix("skill_").unwrap_or(s)
}

fn find_data() -> Result<PathBuf, String> {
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
    Err("could not find data/pack.json".into())
}

fn bar(label: &str, v: f64, max: f64, width: usize) -> String {
    let n = if max <= 0.0 {
        0
    } else {
        ((v / max) * width as f64).round() as usize
    };
    let n = n.min(width);
    format!(
        "{label:6} {:3.0} │{}{}│",
        v,
        "█".repeat(n),
        "·".repeat(width.saturating_sub(n))
    )
}

fn ui(f: &mut ratatui::Frame, app: &App) {
    let area = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(3),
        ])
        .split(area);

    let title = match app.screen {
        Screen::Title => "■ CHRONICLE-KIT DEVUI ■",
        Screen::MainMenu => "■ MAIN MENU ■",
        Screen::MintMenu => "■ MINT ■",
        Screen::Profile => "■ TRAINER SHEET ■",
        Screen::Context => "■ WORLD CONTEXT ■",
        Screen::Body => "■ BODY CHANNELS ■",
        Screen::Actions => "■ ACTIONS ■",
        Screen::Skills => "■ SKILLS / ATROPHY ■",
        Screen::Log => "■ LOG ■",
    };

    let header = Paragraph::new(Line::from(vec![
        Span::styled(title, Style::default().fg(GB_FG).add_modifier(Modifier::BOLD)),
        Span::styled(
            format!("  t={}  {}", app.world_tick, app.era_id()),
            Style::default().fg(GB_DIM),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(GB_HI))
            .style(Style::default().bg(GB_BG).fg(GB_FG)),
    );
    f.render_widget(header, chunks[0]);

    let body_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(GB_HI))
        .style(Style::default().bg(GB_BG).fg(GB_FG))
        .title(match app.screen {
            Screen::Title => " press ENTER ",
            _ => " ↑↓  ENTER  ESC ",
        });

    let inner = body_block.inner(chunks[1]);
    f.render_widget(body_block, chunks[1]);

    match app.screen {
        Screen::Title => {
            let p = Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    "  CONTINUOUS SIM CORE",
                    Style::default().fg(GB_FG).add_modifier(Modifier::BOLD),
                )),
                Line::from(Span::styled(
                    "  mint · context · body · forget",
                    Style::default().fg(GB_HI),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "  (dev tool — not a ship client)",
                    Style::default().fg(GB_DIM),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "     ▶ NEW GAME",
                    Style::default().fg(GB_ALERT).add_modifier(Modifier::BOLD),
                )),
            ])
            .style(Style::default().bg(GB_BG).fg(GB_FG));
            f.render_widget(p, inner);
        }
        Screen::MainMenu | Screen::MintMenu | Screen::Actions | Screen::Skills => {
            let items: Vec<String> = match app.screen {
                Screen::MainMenu => app.main_items().into_iter().map(str::to_string).collect(),
                Screen::MintMenu => app.mint_items(),
                Screen::Actions => app.action_items().into_iter().map(str::to_string).collect(),
                Screen::Skills => app.skill_items(),
                _ => vec![],
            };
            let list_items: Vec<ListItem> = items
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let selected = i == app.menu_idx.min(items.len().saturating_sub(1));
                    let prefix = if selected { "▶ " } else { "  " };
                    let style = if selected {
                        Style::default()
                            .fg(GB_BG)
                            .bg(GB_FG)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(GB_FG)
                    };
                    ListItem::new(format!("{prefix}{t}")).style(style)
                })
                .collect();
            let mut state = ListState::default();
            state.select(Some(app.menu_idx.min(items.len().saturating_sub(1))));
            let list = List::new(list_items).style(Style::default().bg(GB_BG));
            f.render_stateful_widget(list, inner, &mut state);
        }
        Screen::Profile => {
            let text = if let Some(p) = &app.profile {
                let mut lines = vec![
                    format!("OCC  {}", p.occupation_id),
                    format!("ERA  {}   SEED {}", p.era_id, p.seed),
                    format!("TAGS {:?}", p.tags),
                    format!("SKILLS ({})", p.skill_ids.len()),
                    String::new(),
                ];
                for s in p.skill_ids.iter().take(14) {
                    let r = p.skill_ranks.get(s).copied().unwrap_or(Rank::Basic);
                    let last = p.skill_last_used.get(s).copied().unwrap_or(0);
                    lines.push(format!(" · {} {:?}  last={}", short_id(s), r, last));
                }
                if p.skill_ids.len() > 14 {
                    lines.push(format!(" … +{} more", p.skill_ids.len() - 14));
                }
                lines.join("\n")
            } else {
                "No agent. MAIN → MINT.".into()
            };
            f.render_widget(
                Paragraph::new(text)
                    .style(Style::default().fg(GB_FG).bg(GB_BG))
                    .wrap(Wrap { trim: false }),
                inner,
            );
        }
        Screen::Context => {
            let techs: Vec<_> = app.context.tech_flags.iter().cloned().collect();
            let items: Vec<_> = app.context.item_classes.iter().cloned().collect();
            let mut lines = vec![
                format!("ID   {}", app.context.id),
                format!("ERA  {:?}", app.context.era_id),
                format!("TECH FLAGS ({})  // majority floor sample", techs.len()),
            ];
            for t in techs.iter().take(16) {
                lines.push(format!("  ■ {t}"));
            }
            if techs.len() > 16 {
                lines.push(format!("  … +{}", techs.len() - 16));
            }
            lines.push(String::new());
            lines.push(format!("ITEM CLASSES ({})", items.len()));
            for i in items.iter().take(10) {
                lines.push(format!("  · {i}"));
            }
            f.render_widget(
                Paragraph::new(lines.join("\n")).style(Style::default().fg(GB_FG).bg(GB_BG)),
                inner,
            );
        }
        Screen::Body => {
            let text = if let Some(b) = &app.body {
                let c = &b.channels;
                let l = &b.limits;
                vec![
                    bar("HP", c.health, l.max_health, 16),
                    bar("STM", c.stamina, l.max_stamina, 16),
                    bar("HUN", c.hunger, l.max_hunger, 16),
                    bar("THR", c.thirst, l.max_thirst, 16),
                    bar("FAT", c.fatigue, l.max_fatigue, 16),
                    format!("alive={}  body_tick={}", b.alive, b.tick),
                    format!(
                        "effects: {}",
                        b.effects
                            .iter()
                            .map(|e| e.id.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                ]
                .join("\n")
            } else {
                "No body. MAIN → MINT.".into()
            };
            f.render_widget(
                Paragraph::new(text).style(Style::default().fg(GB_FG).bg(GB_BG)),
                inner,
            );
        }
        Screen::Log => {
            let text = app.log.iter().rev().take(20).cloned().rev().collect::<Vec<_>>().join("\n");
            f.render_widget(
                Paragraph::new(text).style(Style::default().fg(GB_HI).bg(GB_BG)),
                inner,
            );
        }
    }

    let foot = Paragraph::new(Span::styled(
        format!(" {} ", app.status),
        Style::default().fg(GB_ALERT),
    ))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(GB_DIM))
            .style(Style::default().bg(GB_BG)),
    );
    f.render_widget(foot, chunks[2]);

    let _ = Rect::default();
}

fn main() -> io::Result<()> {
    let data = match find_data() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let mut app = match App::new(data) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("load failed: {e}");
            std::process::exit(1);
        }
    };

    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(out);
    let mut terminal = Terminal::new(backend)?;

    let result = (|| -> io::Result<()> {
        loop {
            terminal.draw(|f| ui(f, &app))?;
            if event::poll(Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        if !app.on_key(key.code) {
                            break;
                        }
                        if app.status == "__QUIT__" {
                            break;
                        }
                    }
                }
            }
        }
        Ok(())
    })();

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

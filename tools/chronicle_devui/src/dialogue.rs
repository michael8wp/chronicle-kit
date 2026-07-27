//! Dev-only stub conversations. **Not** a ship dialogue system.
//!
//! Lines are generated from live [`Profile`] / [`ContextState`] / body channels
//! so hosts can see how identity + majority floor + vitals *could* feed talk.
//! Hosts own real dialogue forever; this is a playground.

use chronicle_join::ContextState;
use era_skills::{ContentPack, Profile, Rank};
use vital_graph::BodyState;

/// One selectable reply in a conversation.
#[derive(Debug, Clone)]
pub struct Choice {
    /// Short GB-menu label.
    pub label: String,
    /// What selecting does.
    pub action: ChoiceAction,
}

/// Result of picking a choice (devui handles side effects).
#[derive(Debug, Clone)]
pub enum ChoiceAction {
    /// End conversation.
    End,
    /// Jump to topic index in the current script.
    Jump(usize),
    /// Practice first shared skill (if any).
    PracticeTrade,
    /// Offer food to speaker (body apply on player).
    OfferGrain,
    /// Re-run probe: can this NPC use a bronze spear?
    ProbeBronzeSpear,
    /// NPC practices their first skill once.
    NpcPractices,
}

/// Active talk session (Pokémon-style text box + choice menu).
#[derive(Debug, Clone)]
pub struct TalkSession {
    /// Display name in the dialog frame.
    pub speaker: String,
    /// Index into party (NPC being spoken to).
    pub party_idx: usize,
    /// Scripted beats (already filled with state-aware lines).
    pub beats: Vec<TalkBeat>,
    /// Current beat.
    pub beat_idx: usize,
    /// Choice cursor when beat has choices.
    pub choice_idx: usize,
    /// Scrolling log of lines already shown this talk.
    pub history: Vec<String>,
}

/// One dialog beat: text + optional choices.
#[derive(Debug, Clone)]
pub struct TalkBeat {
    /// Lines shown in the dialog window.
    pub text: Vec<String>,
    /// If empty, Enter advances / ends.
    pub choices: Vec<Choice>,
}

impl TalkSession {
    /// Build a state-driven stub conversation with `npc` in the party.
    pub fn open(
        pack: &ContentPack,
        player: Option<&Profile>,
        player_body: Option<&BodyState>,
        npc: &Profile,
        party_idx: usize,
        context: &ContextState,
        world_tick: u64,
    ) -> Self {
        let occ_name = pack
            .get_occupation(&npc.occupation_id)
            .map(|o| o.name.as_str())
            .unwrap_or(npc.occupation_id.as_str());
        let speaker = format!("{occ_name}");
        let beats = build_script(pack, player, player_body, npc, context, world_tick);
        let mut s = Self {
            speaker: speaker.clone(),
            party_idx,
            beats,
            beat_idx: 0,
            choice_idx: 0,
            history: vec![format!("— talk with {speaker} —")],
        };
        s.push_current_to_history();
        s
    }

    fn push_current_to_history(&mut self) {
        if let Some(b) = self.beats.get(self.beat_idx) {
            for line in &b.text {
                self.history.push(line.clone());
            }
        }
    }

    /// Current beat text joined for the dialog box.
    pub fn current_text(&self) -> String {
        self.beats
            .get(self.beat_idx)
            .map(|b| b.text.join("\n"))
            .unwrap_or_else(|| "…".into())
    }

    pub fn current_choices(&self) -> &[Choice] {
        self.beats
            .get(self.beat_idx)
            .map(|b| b.choices.as_slice())
            .unwrap_or(&[])
    }

    pub fn at_end(&self) -> bool {
        self.beat_idx >= self.beats.len()
    }

    /// Advance without choices, or return the selected choice action.
    pub fn confirm(&mut self) -> Option<ChoiceAction> {
        if self.at_end() {
            return Some(ChoiceAction::End);
        }
        let choices = self.current_choices().to_vec();
        if choices.is_empty() {
            self.beat_idx += 1;
            if self.at_end() {
                return Some(ChoiceAction::End);
            }
            self.choice_idx = 0;
            self.push_current_to_history();
            return None;
        }
        let i = self.choice_idx.min(choices.len().saturating_sub(1));
        let action = choices[i].action.clone();
        match &action {
            ChoiceAction::Jump(n) => {
                self.beat_idx = *n;
                self.choice_idx = 0;
                if !self.at_end() {
                    self.push_current_to_history();
                }
            }
            ChoiceAction::End => {
                self.beat_idx = self.beats.len();
            }
            _ => {
                // Side-effect actions: stay on beat so host can see result log, then auto-advance.
                self.beat_idx += 1;
                if !self.at_end() {
                    self.choice_idx = 0;
                    self.push_current_to_history();
                }
            }
        }
        Some(action)
    }
}

fn build_script(
    pack: &ContentPack,
    player: Option<&Profile>,
    player_body: Option<&BodyState>,
    npc: &Profile,
    context: &ContextState,
    world_tick: u64,
) -> Vec<TalkBeat> {
    let occ = pack.get_occupation(&npc.occupation_id);
    let occ_name = occ.map(|o| o.name.as_str()).unwrap_or("villager");
    let historical = occ
        .map(|o| o.historical.as_str())
        .unwrap_or("They work with their hands.");

    let top_skill = npc.skill_ids.first().cloned().unwrap_or_default();
    let top_rank = npc
        .skill_ranks
        .get(&top_skill)
        .copied()
        .unwrap_or(Rank::Basic);
    let top_short = short_skill(&top_skill);

    let mut techs: Vec<_> = context.tech_flags.iter().cloned().collect();
    techs.sort();
    let tech_line = if techs.is_empty() {
        "This place has almost no shared craft floor…".into()
    } else if techs.iter().any(|t| t.contains("bronze")) {
        "You can smell the foundry — bronze is common knowledge here.".into()
    } else if techs.iter().any(|t| t.contains("agriculture")) {
        "Fields and grain set the pace of the village.".into()
    } else {
        format!(
            "Folks around here take {} for granted.",
            techs.first().map(|s| s.as_str()).unwrap_or("craft")
        )
    };

    let body_react: String = match player_body {
        Some(b) if !b.alive => "…you're not looking well. At all.".into(),
        Some(b) if b.channels.health < b.limits.max_health * 0.4 => {
            "You're hurt. Sit before you fall over.".into()
        }
        Some(b) if b.channels.hunger > b.limits.max_hunger * 0.7 => {
            "Your stomach is louder than the forge.".into()
        }
        Some(b) if b.channels.stamina < b.limits.max_stamina * 0.25 => {
            "Catch your breath — work can wait a tick.".into()
        }
        _ => "You look steady enough to talk shop.".into(),
    };

    let player_job = player
        .map(|p| {
            pack.get_occupation(&p.occupation_id)
                .map(|o| o.name.clone())
                .unwrap_or_else(|| p.occupation_id.clone())
        })
        .unwrap_or_else(|| "wanderer".into());

    let shared = player
        .map(|p| {
            p.skill_ids
                .iter()
                .filter(|s| npc.skill_ids.iter().any(|n| n == *s))
                .take(3)
                .map(|s| short_skill(s))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let shared_line = if shared.is_empty() {
        format!("A {player_job}, eh? Different path from mine.")
    } else {
        format!(
            "We both know a little about {}.",
            shared.join(", ")
        )
    };

    let advanced_count = npc
        .skill_ranks
        .values()
        .filter(|r| **r == Rank::Advanced)
        .count();
    let pride = if advanced_count >= 2 {
        format!("I've got real mastery in {advanced_count} crafts — not everyone bothers.")
    } else {
        format!("My best work is {top_short} ({top_rank:?}). Practice keeps it.")
    };

    // Topic anchors for Jump targets:
    // 0 greet, 1 world, 2 trade, 3 body, 4 bye
    vec![
        TalkBeat {
            text: vec![
                format!("… {occ_name} looks up."),
                format!("\"{historical}\""),
                format!("(t={world_tick} · {} skills on sheet)", npc.skill_ids.len()),
            ],
            choices: vec![
                Choice {
                    label: "Ask about the town".into(),
                    action: ChoiceAction::Jump(1),
                },
                Choice {
                    label: "Talk trade / craft".into(),
                    action: ChoiceAction::Jump(2),
                },
                Choice {
                    label: "How do I look?".into(),
                    action: ChoiceAction::Jump(3),
                },
                Choice {
                    label: "Leave".into(),
                    action: ChoiceAction::End,
                },
            ],
        },
        // 1 — world / context
        TalkBeat {
            text: vec![
                format!("\"{tech_line}\""),
                format!(
                    "Context `{}` carries {} tech flags.",
                    context.id,
                    context.tech_flags.len()
                ),
                "If enough people forget foundations, the floor can drop.".into(),
            ],
            choices: vec![
                Choice {
                    label: "About bronze work…".into(),
                    action: ChoiceAction::ProbeBronzeSpear,
                },
                Choice {
                    label: "Back".into(),
                    action: ChoiceAction::Jump(0),
                },
                Choice {
                    label: "Leave".into(),
                    action: ChoiceAction::End,
                },
            ],
        },
        // 2 — trade
        TalkBeat {
            text: vec![
                format!("\"{shared_line}\""),
                format!("\"{pride}\""),
                "Want to work a skill while we talk? (growth + anti-atrophy)".into(),
            ],
            choices: vec![
                Choice {
                    label: "Practice together".into(),
                    action: ChoiceAction::PracticeTrade,
                },
                Choice {
                    label: "Watch them practice".into(),
                    action: ChoiceAction::NpcPractices,
                },
                Choice {
                    label: "Offer grain".into(),
                    action: ChoiceAction::OfferGrain,
                },
                Choice {
                    label: "Back".into(),
                    action: ChoiceAction::Jump(0),
                },
            ],
        },
        // 3 — body
        TalkBeat {
            text: vec![
                format!("\"{body_react}\""),
                "Vitals are continuous — no battle mode switch.".into(),
            ],
            choices: vec![
                Choice {
                    label: "Offer grain".into(),
                    action: ChoiceAction::OfferGrain,
                },
                Choice {
                    label: "Back".into(),
                    action: ChoiceAction::Jump(0),
                },
                Choice {
                    label: "Leave".into(),
                    action: ChoiceAction::End,
                },
            ],
        },
        // 4 — post-probe flavor (optional land)
        TalkBeat {
            text: vec![
                "\"Come back when the majority learns something new.\"".into(),
                "…or when someone forgets what everyone used to know.".into(),
            ],
            choices: vec![
                Choice {
                    label: "Thanks".into(),
                    action: ChoiceAction::End,
                },
            ],
        },
    ]
}

fn short_skill(s: &str) -> String {
    s.strip_prefix("skill_").unwrap_or(s).replace('_', " ")
}

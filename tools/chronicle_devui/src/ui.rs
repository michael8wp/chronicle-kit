//! Game Boy Color–ish layout: party strip · menu/detail · dialog box · status.

use crate::app::{bar, short_job, short_skill, App, Screen};
use era_skills::Rank;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Gauge, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

const GB_BG: Color = Color::Rgb(15, 56, 15);
const GB_FG: Color = Color::Rgb(155, 188, 15);
const GB_HI: Color = Color::Rgb(139, 172, 15);
const GB_DIM: Color = Color::Rgb(48, 98, 48);
const GB_ALERT: Color = Color::Rgb(196, 160, 0);
const GB_FRAME: Color = Color::Rgb(48, 98, 48);

fn gb_block(title: &str) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(GB_HI))
        .style(Style::default().bg(GB_BG).fg(GB_FG))
        .title(Span::styled(
            format!(" {title} "),
            Style::default().fg(GB_ALERT).add_modifier(Modifier::BOLD),
        ))
}

fn menu_list(items: &[String], selected: usize) -> (List<'static>, ListState) {
    let list_items: Vec<ListItem> = items
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let sel = i == selected.min(items.len().saturating_sub(1));
            let prefix = if sel { "▶ " } else { "  " };
            let style = if sel {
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
    if !items.is_empty() {
        state.select(Some(selected.min(items.len().saturating_sub(1))));
    }
    (
        List::new(list_items).style(Style::default().bg(GB_BG).fg(GB_FG)),
        state,
    )
}

fn render_menu(f: &mut Frame, area: Rect, items: Vec<String>, selected: usize) {
    let (list, mut state) = menu_list(&items, selected);
    f.render_stateful_widget(list, area, &mut state);
}

fn party_strip_lines(app: &App) -> Vec<Line<'static>> {
    if app.party.is_empty() {
        return vec![Line::from(Span::styled(
            "  (no agents — MINT or SEED village)",
            Style::default().fg(GB_DIM),
        ))];
    }
    app.party
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let focus = i == app.focus;
            let mark = if focus { "▶" } else { " " };
            let tag = if a.is_player { "YOU" } else { "NPC" };
            let hp_pct = if a.body.limits.max_health > 0.0 {
                a.body.channels.health / a.body.limits.max_health
            } else {
                0.0
            };
            let style = if focus {
                Style::default()
                    .fg(GB_BG)
                    .bg(GB_FG)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(GB_FG)
            };
            Line::from(Span::styled(
                format!(
                    "{mark}{tag} {} HP{:.0}% {}",
                    a.label,
                    hp_pct * 100.0,
                    short_job(&a.profile.occupation_id)
                ),
                style,
            ))
        })
        .collect()
}

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();
    // Fill background
    f.render_widget(
        Block::default().style(Style::default().bg(GB_BG)),
        area,
    );

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // title
            Constraint::Length(5),  // party strip
            Constraint::Min(8),     // main
            Constraint::Length(7),  // dialog
            Constraint::Length(3),  // status
        ])
        .split(area);

    // --- Title ---
    let title = match app.screen {
        Screen::Title => "■ CHRONICLE-KIT  ·  DEVUI ■",
        Screen::MainMenu => "■ MAIN  ·  overworld hub ■",
        Screen::Party => "■ PARTY  ·  set focus ■",
        Screen::MintMenu => "■ MINT  ·  identity ■",
        Screen::Profile => "■ TRAINER SHEET ■",
        Screen::Context => "■ WORLD CONTEXT  ·  majority floor ■",
        Screen::Body => "■ BODY  ·  continuous vitals ■",
        Screen::Actions => "■ ACTIONS  ·  apply / tick ■",
        Screen::Skills => "■ SKILLS  ·  practice / atrophy ■",
        Screen::TalkPick => "■ TALK  ·  pick NPC ■",
        Screen::Talk => "■ CONVERSATION  ·  stub dialogue ■",
        Screen::Check => "■ CHECK  ·  can_use probes ■",
        Screen::World => "■ WORLD  ·  context / clock ■",
        Screen::Log => "■ LOG ■",
    };
    let ctx_short = {
        let n = app.context.tech_flags.len();
        format!("{} techs", n)
    };
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            title,
            Style::default().fg(GB_FG).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(
                "  t={}  era={}  ctx={}  party={}",
                app.world_tick,
                app.era_id(),
                ctx_short,
                app.party.len()
            ),
            Style::default().fg(GB_DIM),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(GB_FRAME))
            .style(Style::default().bg(GB_BG)),
    );
    f.render_widget(header, root[0]);

    // --- Party strip ---
    let party_p = Paragraph::new(party_strip_lines(app)).block(gb_block("PARTY"));
    f.render_widget(party_p, root[1]);

    // --- Main content ---
    let main_block = gb_block(match app.screen {
        Screen::Title => "press ENTER",
        Screen::Talk => "dialog + choices",
        _ => "↑↓  ENTER  ESC  Q",
    });
    let main_inner = main_block.inner(root[2]);
    f.render_widget(main_block, root[2]);

    match app.screen {
        Screen::Title => {
            let p = Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    "   ╔══════════════════════════╗",
                    Style::default().fg(GB_HI),
                )),
                Line::from(Span::styled(
                    "   ║   CONTINUOUS SIM CORE    ║",
                    Style::default().fg(GB_FG).add_modifier(Modifier::BOLD),
                )),
                Line::from(Span::styled(
                    "   ║ mint · talk · body · forget ║",
                    Style::default().fg(GB_HI),
                )),
                Line::from(Span::styled(
                    "   ╚══════════════════════════╝",
                    Style::default().fg(GB_HI),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "     ▶  NEW GAME",
                    Style::default().fg(GB_ALERT).add_modifier(Modifier::BOLD),
                )),
                Line::from(Span::styled(
                    "   (dev tool — dialogue is stub only)",
                    Style::default().fg(GB_DIM),
                )),
            ])
            .style(Style::default().bg(GB_BG));
            f.render_widget(p, main_inner);
        }
        Screen::MainMenu => {
            let items: Vec<String> = app.main_items().into_iter().map(str::to_string).collect();
            render_menu(f, main_inner, items, app.menu_idx);
        }
        Screen::Party => render_menu(f, main_inner, app.party_items(), app.menu_idx),
        Screen::MintMenu => render_menu(f, main_inner, app.mint_items(), app.menu_idx),
        Screen::Actions => {
            let items: Vec<String> = app.action_items().into_iter().map(str::to_string).collect();
            render_menu(f, main_inner, items, app.menu_idx);
        }
        Screen::Skills => render_menu(f, main_inner, app.skill_items(), app.menu_idx),
        Screen::Check => {
            let items: Vec<String> = app.check_items().into_iter().map(str::to_string).collect();
            render_menu(f, main_inner, items, app.menu_idx);
        }
        Screen::World => {
            let items: Vec<String> = app.world_items().into_iter().map(str::to_string).collect();
            render_menu(f, main_inner, items, app.menu_idx);
        }
        Screen::TalkPick => render_menu(f, main_inner, app.talk_pick_items(), app.menu_idx),
        Screen::Talk => {
            // Left: history, right: choices
            let cols = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
                .split(main_inner);
            if let Some(talk) = &app.talk {
                let hist = talk
                    .history
                    .iter()
                    .rev()
                    .take(12)
                    .cloned()
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<Vec<_>>()
                    .join("\n");
                f.render_widget(
                    Paragraph::new(hist)
                        .style(Style::default().fg(GB_HI).bg(GB_BG))
                        .wrap(Wrap { trim: false })
                        .block(
                            Block::default()
                                .borders(Borders::RIGHT)
                                .border_style(Style::default().fg(GB_DIM))
                                .title(" history "),
                        ),
                    cols[0],
                );
                let choices: Vec<String> = talk
                    .current_choices()
                    .iter()
                    .map(|c| c.label.clone())
                    .collect();
                if choices.is_empty() {
                    f.render_widget(
                        Paragraph::new("  (Enter to continue)")
                            .style(Style::default().fg(GB_ALERT).bg(GB_BG)),
                        cols[1],
                    );
                } else {
                    render_menu(f, cols[1], choices, app.menu_idx);
                }
            }
        }
        Screen::Profile => {
            let text = if let Some(a) = app.focused() {
                let p = &a.profile;
                let mut lines = vec![
                    format!("{}  [{}]", a.label, if a.is_player { "YOU" } else { "NPC" }),
                    format!("OCC  {}", p.occupation_id),
                    format!("ERA  {}   SEED {}", p.era_id, p.seed),
                    format!("TAGS {:?}", p.tags),
                    format!("SKILLS ({})  practice toward next rank", p.skill_ids.len()),
                    String::new(),
                ];
                for s in p.skill_ids.iter().take(16) {
                    let r = p.skill_ranks.get(s).copied().unwrap_or(Rank::Basic);
                    let prac = p.skill_practice.get(s).copied().unwrap_or(0);
                    let last = p.skill_last_used.get(s).copied().unwrap_or(0);
                    lines.push(format!(
                        " · {} {:?}  prac={}/{} last={}",
                        short_skill(s),
                        r,
                        prac,
                        app.growth.uses_per_promotion,
                        last
                    ));
                }
                lines.join("\n")
            } else {
                "No focus. MAIN → MINT or SEED village.".into()
            };
            f.render_widget(
                Paragraph::new(text)
                    .style(Style::default().fg(GB_FG).bg(GB_BG))
                    .wrap(Wrap { trim: false }),
                main_inner,
            );
        }
        Screen::Context => {
            let techs: Vec<_> = app.context.tech_flags.iter().cloned().collect();
            let items: Vec<_> = app.context.item_classes.iter().cloned().collect();
            let mut lines = vec![
                format!("ID   {}", app.context.id),
                format!("ERA  {:?}", app.context.era_id),
                format!(
                    "TECH FLAGS ({})  // majority floor — not bleeding edge",
                    techs.len()
                ),
            ];
            for t in techs.iter().take(18) {
                lines.push(format!("  ■ {t}"));
            }
            if techs.len() > 18 {
                lines.push(format!("  … +{}", techs.len() - 18));
            }
            lines.push(String::new());
            lines.push(format!("ITEM CLASSES ({})", items.len()));
            for i in items.iter().take(12) {
                lines.push(format!("  · {i}"));
            }
            f.render_widget(
                Paragraph::new(lines.join("\n")).style(Style::default().fg(GB_FG).bg(GB_BG)),
                main_inner,
            );
        }
        Screen::Body => {
            if let Some(a) = app.focused() {
                let b = &a.body;
                let c = &b.channels;
                let l = &b.limits;
                // gauges row
                let rows = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(1),
                        Constraint::Length(1),
                        Constraint::Length(1),
                        Constraint::Length(1),
                        Constraint::Length(1),
                        Constraint::Min(2),
                    ])
                    .split(main_inner);
                let gauges = [
                    ("HP", c.health, l.max_health),
                    ("STM", c.stamina, l.max_stamina),
                    ("HUN", c.hunger, l.max_hunger),
                    ("THR", c.thirst, l.max_thirst),
                    ("FAT", c.fatigue, l.max_fatigue),
                ];
                for (i, (label, v, max)) in gauges.iter().enumerate() {
                    let ratio = if *max > 0.0 { (*v / *max).clamp(0.0, 1.0) } else { 0.0 };
                    let g = Gauge::default()
                        .block(Block::default().style(Style::default().bg(GB_BG)))
                        .gauge_style(Style::default().fg(GB_FG).bg(GB_DIM))
                        .ratio(ratio)
                        .label(format!(
                            "{} {:.0}/{:.0}",
                            label, v, max
                        ));
                    f.render_widget(g, rows[i]);
                }
                let fx = b
                    .effects
                    .iter()
                    .map(|e| e.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                f.render_widget(
                    Paragraph::new(format!(
                        "{}  alive={}  body_tick={}  effects: {}",
                        a.label, b.alive, b.tick, fx
                    ))
                    .style(Style::default().fg(GB_HI).bg(GB_BG)),
                    rows[5],
                );
            } else {
                f.render_widget(
                    Paragraph::new("No body. Mint first.")
                        .style(Style::default().fg(GB_DIM).bg(GB_BG)),
                    main_inner,
                );
            }
        }
        Screen::Log => {
            let text = app
                .log
                .iter()
                .rev()
                .take(22)
                .cloned()
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("\n");
            f.render_widget(
                Paragraph::new(text).style(Style::default().fg(GB_HI).bg(GB_BG)),
                main_inner,
            );
        }
    }

    // --- Dialog box (Pokémon style) ---
    let dialog_text = match app.screen {
        Screen::Talk => app
            .talk
            .as_ref()
            .map(|t| format!("{}\n{}", t.speaker, t.current_text()))
            .unwrap_or_else(|| "…".into()),
        Screen::Title => "A wild continuous sim appeared!\nPress ENTER to start.".into(),
        Screen::MainMenu => {
            if let Some(a) = app.focused() {
                format!(
                    "Focus: {} ({})\nHP {:.0}  ·  {} skills  ·  ctx {}",
                    a.label,
                    short_job(&a.profile.occupation_id),
                    a.body.channels.health,
                    a.profile.skill_ids.len(),
                    app.context.id
                )
            } else {
                "No agents yet.\nTry SEED village for a 5-agent sample.".into()
            }
        }
        Screen::MintMenu => "Mint rolls occupation + skills + ranks.\nHeritage tilts the roll when ON.".into(),
        Screen::Skills => {
            "Practice raises rank (default 5 uses/step).\nIdle skills demote then drop.".into()
        }
        Screen::TalkPick => "Stub dialogue only — host owns real talk.\nLines react to jobs, context, vitals.".into(),
        Screen::Check => "can_use probes: context tech + personal skills.\nFrontier = personal unlock when world lags.".into(),
        Screen::World => {
            "Load hand samples or re-derive from party.\n80% majority floor · not the elite edge.".into()
        }
        Screen::Body => app
            .focused()
            .map(|a| {
                format!(
                    "{}\n{}",
                    a.label,
                    bar("HP", a.body.channels.health, a.body.limits.max_health, 12)
                )
            })
            .unwrap_or_else(|| "…".into()),
        Screen::Profile => "ENTER returns to menu.".into(),
        Screen::Context => format!(
            "Context `{}`\n{} tech flags · {} item classes",
            app.context.id,
            app.context.tech_flags.len(),
            app.context.item_classes.len()
        ),
        Screen::Actions => "Actions hit the FOCUSED agent.\nTick advances body + world clock.".into(),
        Screen::Party => "Select an agent to FOCUs them.\nYOU is the player sheet.".into(),
        Screen::Log => "Recent sim events.".into(),
    };
    let dialog = Paragraph::new(dialog_text)
        .style(Style::default().fg(GB_FG).bg(GB_BG))
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(GB_FG))
                .style(Style::default().bg(GB_BG))
                .title(Span::styled(
                    " ▼ ",
                    Style::default().fg(GB_ALERT).add_modifier(Modifier::BOLD),
                )),
        );
    f.render_widget(dialog, root[3]);

    // --- Status ---
    let foot = Paragraph::new(Span::styled(
        format!(" {} ", app.status),
        Style::default().fg(GB_ALERT).add_modifier(Modifier::BOLD),
    ))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(GB_DIM))
            .style(Style::default().bg(GB_BG)),
    );
    f.render_widget(foot, root[4]);
}

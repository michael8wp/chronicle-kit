//! Dev-only Game Boy Color–style TUI for chronicle-kit.
//!
//! **Not a shipping client.** Exercises mint, heritage, party context derive,
//! practice growth, atrophy, vitals, can_use probes, and **stub conversations**
//! (host owns real dialogue forever).
//!
//! ```bash
//! cargo run -p chronicle_devui
//! ```
//!
//! Keys: ↑↓ / WS move · Enter select · Esc back · Q quit · mint: ←→ +/− F H

mod app;
mod dialogue;
mod ui;

use app::App;
use crossterm::event::{self, Event, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io::{self, stdout};
use std::path::PathBuf;
use std::time::Duration;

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
            terminal.draw(|f| ui::draw(f, &app))?;
            if event::poll(Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press && !app.on_key(key.code) {
                        break;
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

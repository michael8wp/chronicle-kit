//! Interactive integrated host for chronicle-kit development.
//!
//! ```bash
//! cargo run -p kit_sandbox
//! cargo run -p kit_sandbox -- demo              # seed village, then REPL
//! cargo run -p kit_sandbox -- demo "equip bone_point" "status"   # scripted, no REPL
//! ```

use kit_sandbox::{dispatch, CommandResult, HostWorld};
use std::env;
use std::io::{self, BufRead, Write};

fn main() {
    let data = era_skills::workspace_data_dir();
    let mut world = match HostWorld::load(&data) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("load failed: {e}");
            std::process::exit(1);
        }
    };

    println!("=== chronicle-kit sandbox host ===");
    println!("{}", world.status_text());
    println!("type `help` · `mint demo` for a quick village\n");

    let args: Vec<String> = env::args().skip(1).collect();
    let wants_demo = args.iter().any(|a| a == "demo");
    let scripted: Vec<&str> = args
        .iter()
        .filter(|a| a.as_str() != "demo")
        .map(|s| s.as_str())
        .collect();

    if wants_demo {
        match dispatch(&mut world, "mint demo") {
            Ok(CommandResult::Ok(s)) => println!("{s}\n"),
            Ok(CommandResult::Quit) => return,
            Err(e) => eprintln!("demo: {e}"),
        }
    }

    for a in &scripted {
        match dispatch(&mut world, a) {
            Ok(CommandResult::Ok(s)) => {
                if !s.is_empty() {
                    println!("{s}");
                }
            }
            Ok(CommandResult::Quit) => return,
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        }
    }

    // Scripted non-interactive run: exit after commands.
    if !scripted.is_empty() {
        return;
    }

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    loop {
        print!("kit> ");
        let _ = stdout.flush();
        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break, // EOF
            Ok(_) => {}
            Err(_) => break,
        }
        match dispatch(&mut world, &line) {
            Ok(CommandResult::Ok(s)) => {
                if !s.is_empty() {
                    println!("{s}");
                }
            }
            Ok(CommandResult::Quit) => {
                println!("bye");
                break;
            }
            Err(e) => eprintln!("error: {e}"),
        }
    }
}

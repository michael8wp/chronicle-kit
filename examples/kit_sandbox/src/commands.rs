//! Text command surface for the integrated sandbox host.

use crate::world::{HostWorld, SwingTarget, WorldError};
use desktop_combat_host::DesktopAttackKind;
use chronicle_join::RecordMedium;

/// Result of dispatching one command line.
#[derive(Debug)]
pub enum CommandResult {
    /// Print message, continue.
    Ok(String),
    /// Exit REPL.
    Quit,
}

/// Dispatch a single line. Empty lines are no-ops.
pub fn dispatch(world: &mut HostWorld, line: &str) -> Result<CommandResult, WorldError> {
    let line = line.trim();
    if line.is_empty() {
        return Ok(CommandResult::Ok(String::new()));
    }
    let mut parts = line.split_whitespace();
    let cmd = parts.next().unwrap_or("").to_ascii_lowercase();
    let args: Vec<&str> = parts.collect();

    match cmd.as_str() {
        "help" | "?" => Ok(CommandResult::Ok(HELP.into())),
        "quit" | "exit" | "q" => Ok(CommandResult::Quit),
        "status" | "st" => Ok(CommandResult::Ok(world.status_text())),
        "actors" | "ls" => Ok(CommandResult::Ok(world.list_actors())),
        "log" => {
            let n = args
                .first()
                .and_then(|s| s.parse().ok())
                .unwrap_or(20usize);
            let start = world.log.len().saturating_sub(n);
            Ok(CommandResult::Ok(world.log[start..].join("\n")))
        }
        "focus" => {
            let i: usize = args
                .first()
                .ok_or("usage: focus <index>")?
                .parse()
                .map_err(|_| "focus index must be a number")?;
            Ok(CommandResult::Ok(world.set_focus(i)?))
        }
        "mint" => match args.first().copied() {
            Some("arrival") => {
                let era = args.get(1).copied().unwrap_or("NEO");
                Ok(CommandResult::Ok(world.mint_arrival_pc(era)?))
            }
            Some("job") => {
                let job = args.get(1).ok_or("usage: mint job <occupation_id> [era]")?;
                let era = args.get(2).copied().unwrap_or("NEO");
                Ok(CommandResult::Ok(world.mint_job_npc(era, job)?))
            }
            Some("demo") => Ok(CommandResult::Ok(world.seed_demo_village()?)),
            Some("influence") => {
                // mint influence [N] [era] [richness] [lead|base]
                let n: usize = args
                    .get(1)
                    .map(|s| s.parse())
                    .transpose()
                    .map_err(|_| "mint influence N must be a number")?
                    .unwrap_or(5);
                let era = args
                    .get(2)
                    .map(|s| (*s).to_string())
                    .unwrap_or_else(|| world.era_id.clone());
                let richness: f64 = args
                    .get(3)
                    .map(|s| s.parse())
                    .transpose()
                    .map_err(|_| "mint influence richness must be a number")?
                    .unwrap_or(1.0);
                let leadership = args
                    .get(4)
                    .map(|s| matches!(*s, "lead" | "leadership" | "on" | "1" | "true"))
                    .unwrap_or(false);
                Ok(CommandResult::Ok(
                    world.mint_influence_npcs(n, &era, richness, leadership)?,
                ))
            }
            _ => Err(
                "usage: mint arrival [era] | mint job <id> [era] | mint demo | mint influence [N] [era] [r] [lead|base]"
                    .into(),
            ),
        },
        "equip" => {
            let id = args.first().ok_or("usage: equip <weapon_class_id>")?;
            Ok(CommandResult::Ok(world.equip(id)?))
        }
        "wear" => {
            let id = args.first().ok_or("usage: wear <armor_or_shield_id>")?;
            Ok(CommandResult::Ok(world.wear(id)?))
        }
        "block" => {
            let on = match args.first().copied() {
                Some("on") | Some("1") | Some("true") => true,
                Some("off") | Some("0") | Some("false") => false,
                _ => return Err("usage: block on|off".into()),
            };
            Ok(CommandResult::Ok(world.set_block(on)?))
        }
        "swing" | "attack" => {
            // swing light|heavy|thrust [actor:N|animal:<id>] [miss]
            let kind = match args.first().copied().unwrap_or("light") {
                "light" | "l" => DesktopAttackKind::Light,
                "heavy" | "h" => DesktopAttackKind::Heavy,
                "thrust" | "t" => DesktopAttackKind::Thrust,
                other => return Err(format!("unknown attack kind `{other}`").into()),
            };
            let mut hit = true;
            let mut target = SwingTarget::Animal("animal_deer".into());
            for a in args.iter().skip(1) {
                if *a == "miss" {
                    hit = false;
                } else if let Some(rest) = a.strip_prefix("actor:") {
                    let i: usize = rest
                        .parse()
                        .map_err(|_| "actor:N needs number")?;
                    target = SwingTarget::Actor(i);
                } else if let Some(rest) = a.strip_prefix("animal:") {
                    target = SwingTarget::Animal(rest.into());
                } else if a.starts_with("animal_") {
                    target = SwingTarget::Animal((*a).into());
                }
            }
            Ok(CommandResult::Ok(world.swing(kind, target, hit)?))
        }
        "tick" => {
            let n: u64 = args
                .first()
                .map(|s| s.parse())
                .transpose()
                .map_err(|_| "tick N must be a number")?
                .unwrap_or(1);
            Ok(CommandResult::Ok(world.tick_world(n)?))
        }
        "eat" => {
            let food = args.first().copied().unwrap_or("food_grain");
            Ok(CommandResult::Ok(world.eat(food)?))
        }
        "practice" => {
            let skill = args.first().ok_or("usage: practice <skill_id>")?;
            Ok(CommandResult::Ok(world.practice(skill)?))
        }
        "learn" => {
            let skill = args.first().ok_or("usage: learn <skill_id>")?;
            Ok(CommandResult::Ok(world.learn(skill)?))
        }
        "settle" => Ok(CommandResult::Ok(world.settle()?)),
        "rest" => Ok(CommandResult::Ok(world.rest()?)),
        "climate" => {
            world.rederive_climate();
            Ok(CommandResult::Ok(world.community_summary()))
        }
        "community" => Ok(CommandResult::Ok(world.community_summary())),
        "density" => {
            let name = args.first().ok_or("usage: density default|camp|town|city")?;
            Ok(CommandResult::Ok(world.set_density_preset(name)?))
        }
        "era" => match args.first().copied() {
            Some("ready") | Some("transition") => {
                let from = args.get(1).copied().unwrap_or(world.era_id.as_str());
                Ok(CommandResult::Ok(world.era_report(from)))
            }
            Some(era) if era.len() >= 2 && era.chars().all(|c| c.is_ascii_uppercase()) => {
                Ok(CommandResult::Ok(world.set_era(era)))
            }
            Some(era) => Ok(CommandResult::Ok(world.set_era(era))),
            None => Ok(CommandResult::Ok(format!("era_id={}", world.era_id))),
        },
        "atrophy" => Ok(CommandResult::Ok(world.atrophy_pass())),
        "apprentice" => {
            let job = args.first().ok_or("usage: apprentice <occupation_id>")?;
            Ok(CommandResult::Ok(world.apprentice(job)?))
        }
        "advance" => Ok(CommandResult::Ok(world.advance_job()?)),
        "mentor" => {
            let mi: usize = args
                .first()
                .ok_or("usage: mentor <actor_idx> <tech_flag>")?
                .parse()
                .map_err(|_| "mentor index must be a number")?;
            let tech = args.get(1).ok_or("usage: mentor <actor_idx> <tech_flag>")?;
            Ok(CommandResult::Ok(world.mentor_pass(mi, tech)?))
        }
        "probe" => {
            let id = args.first().ok_or("usage: probe <item_class_id>")?;
            Ok(CommandResult::Ok(world.probe_item(id)?))
        }
        "biome" | "biomes" => {
            if args.is_empty() {
                return Ok(CommandResult::Ok(format!("{:?}", world.biome_tags)));
            }
            let tags: Vec<String> = args.iter().map(|s| (*s).into()).collect();
            Ok(CommandResult::Ok(world.set_biomes(tags)))
        }
        "places" | "place" | "map" => match args.first().copied() {
            None | Some("list") | Some("show") => Ok(CommandResult::Ok(world.places_report())),
            Some("path") => {
                // place path <to> | place path <from> <to>
                if args.len() >= 3 {
                    let from = args[1];
                    let to = args[2];
                    Ok(CommandResult::Ok(world.path_report(Some(from), to)?))
                } else {
                    let to = args.get(1).ok_or("usage: place path <to> | place path <from> <to>")?;
                    Ok(CommandResult::Ok(world.path_report(None, to)?))
                }
            }
            Some("go") | Some("travel") => {
                let to = args
                    .get(1)
                    .ok_or("usage: place go <place_id>")?;
                Ok(CommandResult::Ok(world.go_place(to)?))
            }
            Some(id) => {
                // place <id> as shorthand for go if known, else path from active
                if world.places.places.contains_key(id) {
                    Ok(CommandResult::Ok(world.go_place(id)?))
                } else {
                    Err(format!("unknown place `{id}` — try `places`").into())
                }
            }
        },
        "contract" | "contracts" => match args.first().copied() {
            None | Some("list") | Some("show") => Ok(CommandResult::Ok(world.contracts_report())),
            Some("debt") => {
                let amount: u64 = args
                    .get(1)
                    .ok_or("usage: contract debt <amount> [due_in_ticks]")?
                    .parse()
                    .map_err(|_| "amount")?;
                let due = args.get(2).map(|s| s.parse()).transpose().map_err(|_| "due_in")?;
                Ok(CommandResult::Ok(world.contract_open_debt(amount, due)?))
            }
            Some("delivery") => {
                // contract delivery <item> <qty> <to_idx|treasury> [due_in] [recipe]
                let item = args.get(1).ok_or(
                    "usage: contract delivery <item> <qty> <to|treasury> [due_in] [recipe]",
                )?;
                let qty: u64 = args
                    .get(2)
                    .ok_or("qty")?
                    .parse()
                    .map_err(|_| "qty")?;
                let to = args.get(3).ok_or("to actor idx or treasury")?;
                let due = args.get(4).map(|s| s.parse()).transpose().map_err(|_| "due")?;
                let recipe = args.get(5).copied();
                Ok(CommandResult::Ok(world.contract_open_delivery(
                    item, qty, to, due, recipe,
                )?))
            }
            Some("tribute") => {
                let res = args
                    .get(1)
                    .ok_or("usage: contract tribute <res_id> <n> [due_in]")?;
                let n: u64 = args
                    .get(2)
                    .ok_or("n")?
                    .parse()
                    .map_err(|_| "n")?;
                let due = args.get(3).map(|s| s.parse()).transpose().map_err(|_| "due")?;
                Ok(CommandResult::Ok(world.contract_open_tribute(res, n, due)?))
            }
            Some("fulfill") => {
                let id = args.get(1).ok_or("usage: contract fulfill <id>")?;
                Ok(CommandResult::Ok(world.contract_fulfill(id)?))
            }
            Some("breach") => {
                let id = args.get(1).ok_or("usage: contract breach <id>")?;
                // default: breach + people-conflict incident
                if args.get(2).copied() == Some("quiet") {
                    Ok(CommandResult::Ok(world.contract_breach(id)?))
                } else {
                    Ok(CommandResult::Ok(world.contract_breach_with_conflict(id)?))
                }
            }
            Some("cancel") => {
                let id = args.get(1).ok_or("usage: contract cancel <id>")?;
                Ok(CommandResult::Ok(world.contract_cancel(id)?))
            }
            _ => Err(
                "usage: contract list|debt|delivery|tribute|fulfill|breach|cancel".into(),
            ),
        },
        "conflict" | "conflicts" | "feud" | "feuds" => match args.first().copied() {
            None | Some("list") | Some("show") => Ok(CommandResult::Ok(world.conflicts_report())),
            Some("harm") => {
                let t = args.get(1).ok_or("usage: conflict harm <actor_idx|town>")?;
                Ok(CommandResult::Ok(
                    world.conflict_report(chronicle_join::ConflictKind::Harm, t, None)?,
                ))
            }
            Some("theft") => {
                let t = args.get(1).ok_or("usage: conflict theft <actor_idx|town>")?;
                Ok(CommandResult::Ok(
                    world.conflict_report(chronicle_join::ConflictKind::Theft, t, None)?,
                ))
            }
            Some("insult") => {
                let t = args.get(1).ok_or("usage: conflict insult <actor_idx|town>")?;
                Ok(CommandResult::Ok(
                    world.conflict_report(chronicle_join::ConflictKind::Insult, t, None)?,
                ))
            }
            Some("breach") => {
                // conflict breach <contract_id> — alias
                let id = args.get(1).ok_or("usage: conflict breach <contract_id>")?;
                Ok(CommandResult::Ok(world.contract_breach_with_conflict(id)?))
            }
            Some("cool") => {
                let id = args.get(1).ok_or("usage: conflict cool <feud_id> [close]")?;
                let close = args.get(2).copied() == Some("close");
                Ok(CommandResult::Ok(world.feud_cool(id, close)?))
            }
            _ => Err(
                "usage: conflict list|harm|theft|insult|breach|cool  (host-reported; not PvP damage)"
                    .into(),
            ),
        },
        "go" => {
            let to = args.first().ok_or("usage: go <place_id>")?;
            Ok(CommandResult::Ok(world.go_place(to)?))
        }
        "path" => {
            if args.len() >= 2 {
                Ok(CommandResult::Ok(world.path_report(Some(args[0]), args[1])?))
            } else {
                let to = args.first().ok_or("usage: path <to> | path <from> <to>")?;
                Ok(CommandResult::Ok(world.path_report(None, to)?))
            }
        }
        "ecosystem" | "eco" => {
            world.rebalance_ecosystem();
            let mut lines = world.ecosystem_lines();
            if lines.is_empty() {
                lines.push("(no animals at density > 0)".into());
            }
            Ok(CommandResult::Ok(lines.join("\n")))
        }
        "economy" => {
            let era = args.first().copied().unwrap_or(world.era_id.as_str());
            Ok(CommandResult::Ok(world.economy_report(era)))
        }
        "stock" => match args.first().copied() {
            Some("add") => {
                let id = args.get(1).ok_or("usage: stock add <res_id> <n>")?;
                let n: u64 = args
                    .get(2)
                    .ok_or("usage: stock add <res_id> <n>")?
                    .parse()
                    .map_err(|_| "n must be a number")?;
                Ok(CommandResult::Ok(world.stock_add(id, n)))
            }
            Some("list") | None => {
                let mut lines: Vec<_> = world
                    .stocks
                    .amounts
                    .iter()
                    .map(|(k, v)| format!("{k} = {v}"))
                    .collect();
                if lines.is_empty() {
                    lines.push("(empty stockpile)".into());
                }
                Ok(CommandResult::Ok(lines.join("\n")))
            }
            _ => Err("usage: stock list | stock add <id> <n>".into()),
        },
        "craft" => {
            let id = args.first().ok_or("usage: craft <recipe_id>")?;
            Ok(CommandResult::Ok(world.try_craft(id)?))
        }
        "recipes" => Ok(CommandResult::Ok(world.list_recipes())),
        "crafters" => {
            let id = args.first().ok_or("usage: crafters <recipe_id>")?;
            Ok(CommandResult::Ok(world.crafters_for(id)?))
        }
        "passport" => match args.first().copied() {
            Some("import") => Ok(CommandResult::Ok(world.passport_import_clone()?)),
            _ => Ok(CommandResult::Ok(world.passport_json()?)),
        },
        "coverage" => Ok(CommandResult::Ok(HostWorld::coverage_report().into())),
        "archive" => match args.first().copied() {
            None | Some("list") | Some("show") => Ok(CommandResult::Ok(world.archive_summary())),
            Some("deposit") => {
                let id = args.get(1).ok_or("usage: archive deposit <doc_id>")?;
                Ok(CommandResult::Ok(world.archive_deposit(id)?))
            }
            Some("withdraw") => {
                let id = args.get(1).ok_or("usage: archive withdraw <doc_id>")?;
                Ok(CommandResult::Ok(world.archive_withdraw(id)?))
            }
            _ => Err("usage: archive | archive deposit|withdraw <doc_id>".into()),
        },
        "forge" => {
            let skill = args.first().ok_or("usage: forge <skill_id> [scroll|tablet|book]")?;
            let medium = args
                .get(1)
                .and_then(|s| chronicle_join::RecordMedium::parse(s))
                .unwrap_or(chronicle_join::RecordMedium::Tablet);
            Ok(CommandResult::Ok(world.forge(skill, medium, None)?))
        }
        "inspect" => {
            let id = args.first().ok_or("usage: inspect <doc_id>")?;
            Ok(CommandResult::Ok(world.inspect_doc(id)?))
        }
        "inscribe" => {
            // inscribe <skill_id> [scroll|tablet|book] [source:N] [writer:N]
            let skill = args.first().ok_or(
                "usage: inscribe <skill_id> [scroll|tablet|book] [source:N] [writer:N]",
            )?;
            let mut medium = RecordMedium::Scroll;
            let mut source_idx = None;
            let mut writer_idx = None;
            for a in args.iter().skip(1) {
                if let Some(m) = RecordMedium::parse(a) {
                    medium = m;
                } else if let Some(rest) = a.strip_prefix("source:") {
                    source_idx = Some(
                        rest.parse()
                            .map_err(|_| "source:N needs number")?,
                    );
                } else if let Some(rest) = a.strip_prefix("writer:") {
                    writer_idx = Some(
                        rest.parse()
                            .map_err(|_| "writer:N needs number")?,
                    );
                }
            }
            Ok(CommandResult::Ok(world.inscribe(
                skill, medium, source_idx, writer_idx,
            )?))
        }
        "study" => {
            let id = args.first().ok_or("usage: study <doc_id>")?;
            Ok(CommandResult::Ok(world.study(id)?))
        }
        "defend" => match args.first().copied() {
            Some("resolve") | Some("night") | Some("raid") => {
                let scale: f64 = args
                    .get(1)
                    .map(|s| s.parse())
                    .transpose()
                    .map_err(|_| "defend resolve [threat_scale]")?
                    .unwrap_or(1.0);
                Ok(CommandResult::Ok(world.defense_resolve(scale)?))
            }
            Some("assess") | None => Ok(CommandResult::Ok(world.defense_assess())),
            _ => Err("usage: defend | defend assess | defend resolve [scale]".into()),
        },
        "social" => match args.first().copied() {
            Some("on") => Ok(CommandResult::Ok(world.set_social_mode(true))),
            Some("off") => Ok(CommandResult::Ok(world.set_social_mode(false))),
            Some("status") | None => Ok(CommandResult::Ok(world.social_status())),
            _ => Err("usage: social | social on|off|status".into()),
        },
        "standing" => match args.first().copied() {
            Some("set") => {
                // standing set <access> [actor:N]
                let access: f64 = args
                    .get(1)
                    .ok_or("usage: standing set <0..1> [actor:N]")?
                    .parse()
                    .map_err(|_| "access must be a number")?;
                let mut idx = None;
                if let Some(a) = args.get(2) {
                    if let Some(rest) = a.strip_prefix("actor:") {
                        idx = Some(rest.parse().map_err(|_| "actor:N")?);
                    }
                }
                Ok(CommandResult::Ok(world.standing_set(idx, access)?))
            }
            Some("reward") => Ok(CommandResult::Ok(world.standing_reward()?)),
            Some("show") | None => Ok(CommandResult::Ok(world.social_status())),
            _ => Err("usage: standing | standing set <v> [actor:N] | standing reward".into()),
        },
        "cohesion" => match args.first().copied() {
            Some("set") => {
                let v: f64 = args
                    .get(1)
                    .ok_or("usage: cohesion set <0..1>")?
                    .parse()
                    .map_err(|_| "cohesion must be a number")?;
                Ok(CommandResult::Ok(world.cohesion_set(v)))
            }
            Some("show") | None => Ok(CommandResult::Ok(format!(
                "cohesion={:.2} free_rider={:.2} fear={:.2}",
                world.cohesion.cohesion_clamped(),
                world.cohesion.free_rider_pressure,
                world.cohesion.fear_pressure
            ))),
            _ => Err("usage: cohesion | cohesion set <0..1>".into()),
        },
        "scenario" => match args.first().copied() {
            Some("fractured") => Ok(CommandResult::Ok(world.scenario_fractured()?)),
            Some("empire") => Ok(CommandResult::Ok(world.scenario_empire()?)),
            _ => Err("usage: scenario fractured|empire".into()),
        },
        "holdings" => {
            let mut idx = None;
            if let Some(a) = args.first() {
                if let Some(rest) = a.strip_prefix("actor:") {
                    idx = Some(rest.parse().map_err(|_| "actor:N")?);
                } else {
                    idx = Some(a.parse().map_err(|_| "holdings [actor_idx]")?);
                }
            }
            Ok(CommandResult::Ok(world.holdings_report(idx)?))
        },
        "climates" => Ok(CommandResult::Ok(world.rederive_all_climates())),
        "tax" => {
            // tax <res_id> <n>
            let rid = args.first().ok_or("usage: tax <resource_id> <n>")?;
            let n: u64 = args
                .get(1)
                .ok_or("usage: tax <resource_id> <n>")?
                .parse()
                .map_err(|_| "n must be number")?;
            Ok(CommandResult::Ok(world.tax_levy(rid, n)?))
        },
        "tribute" => {
            // tribute <from> <to> <res> <n>
            let from = args.first().ok_or("usage: tribute <from_cid> <to_cid> <res> <n>")?;
            let to = args.get(1).ok_or("usage: tribute <from_cid> <to_cid> <res> <n>")?;
            let res = args.get(2).ok_or("usage: tribute <from_cid> <to_cid> <res> <n>")?;
            let n: u64 = args
                .get(3)
                .ok_or("usage: tribute <from_cid> <to_cid> <res> <n>")?
                .parse()
                .map_err(|_| "n")?;
            Ok(CommandResult::Ok(world.tribute(from, to, res, n)?))
        },
        "treasury" => {
            let cid = args.first().copied();
            Ok(CommandResult::Ok(world.treasury_report(cid)))
        },
        "seats" => match args.first().copied() {
            None | Some("era") => Ok(CommandResult::Ok(world.seats_for_era())),
            Some(name) => Ok(CommandResult::Ok(world.seat_report(name)?)),
        },
        "seatseek" => {
            let mut idx = None;
            if let Some(a) = args.first() {
                idx = Some(a.parse().map_err(|_| "seatseek [actor_idx]")?);
            }
            Ok(CommandResult::Ok(world.seatseek_report(idx)?))
        },
        "date" | "calendar" | "season" => match args.first().copied() {
            None | Some("show") | Some("status") => Ok(CommandResult::Ok(world.date_report())),
            Some("day") => {
                let d: u64 = args
                    .get(1)
                    .ok_or("usage: date day <absolute_day>")?
                    .parse()
                    .map_err(|_| "absolute_day")?;
                Ok(CommandResult::Ok(world.set_day(d)))
            }
            Some("advance") | Some("+") => {
                let n: u64 = args
                    .get(1)
                    .map(|s| s.parse())
                    .transpose()
                    .map_err(|_| "date advance [n_seasons]")?
                    .unwrap_or(1);
                Ok(CommandResult::Ok(world.advance_season(n)))
            }
            Some("winter") => {
                // Jump to first day of winter in year 0 for quick lean-season tests
                let dps = world.calendar.days_per_season;
                Ok(CommandResult::Ok(world.set_day(3 * dps)))
            }
            Some("summer") => {
                let dps = world.calendar.days_per_season;
                Ok(CommandResult::Ok(world.set_day(dps)))
            }
            Some("spring") => Ok(CommandResult::Ok(world.set_day(0))),
            Some("autumn") | Some("fall") => {
                let dps = world.calendar.days_per_season;
                Ok(CommandResult::Ok(world.set_day(2 * dps)))
            }
            _ => Err(
                "usage: date | date day <n> | date advance [n] | date spring|summer|autumn|winter"
                    .into(),
            ),
        },
        "bag" => match args.first().copied() {
            Some("add") => {
                let id = args.get(1).ok_or("usage: bag add <item_class> <n> [actor:N]")?;
                let n: u64 = args
                    .get(2)
                    .ok_or("usage: bag add <item_class> <n>")?
                    .parse()
                    .map_err(|_| "n")?;
                let mut idx = None;
                if let Some(a) = args.get(3) {
                    if let Some(rest) = a.strip_prefix("actor:") {
                        idx = Some(rest.parse().map_err(|_| "actor:N")?);
                    }
                }
                Ok(CommandResult::Ok(world.bag_add(id, n, idx)?))
            }
            Some("give") => {
                let to: usize = args
                    .get(1)
                    .ok_or("usage: bag give <to_idx> <item> <n>")?
                    .parse()
                    .map_err(|_| "to_idx")?;
                let id = args.get(2).ok_or("usage: bag give <to> <item> <n>")?;
                let n: u64 = args
                    .get(3)
                    .ok_or("usage: bag give <to> <item> <n>")?
                    .parse()
                    .map_err(|_| "n")?;
                Ok(CommandResult::Ok(world.bag_give(to, id, n)?))
            }
            Some("tax") => {
                let id = args.get(1).ok_or("usage: bag tax <item> <n>")?;
                let n: u64 = args
                    .get(2)
                    .ok_or("usage: bag tax <item> <n>")?
                    .parse()
                    .map_err(|_| "n")?;
                Ok(CommandResult::Ok(world.bag_tax(id, n)?))
            }
            Some("show") | None => {
                let mut idx = None;
                if let Some(a) = args.first() {
                    if *a != "show" {
                        if let Some(rest) = a.strip_prefix("actor:") {
                            idx = Some(rest.parse().map_err(|_| "actor:N")?);
                        } else if let Ok(i) = a.parse() {
                            idx = Some(i);
                        }
                    }
                }
                if let Some(a) = args.get(1) {
                    if let Some(rest) = a.strip_prefix("actor:") {
                        idx = Some(rest.parse().map_err(|_| "actor:N")?);
                    }
                }
                Ok(CommandResult::Ok(world.bag_report(idx)?))
            }
            _ => Err("usage: bag | bag add <item> <n> | bag give <to> <item> <n> | bag tax <item> <n>".into()),
        },
        "snapshot" => match args.first().copied() {
            Some("export") => {
                let server = args.get(1).map(|s| s.as_ref());
                let seq = args.get(2).and_then(|s| s.parse().ok());
                Ok(CommandResult::Ok(world.export_snapshot(server, seq)?))
            }
            Some("import") => {
                // snapshot import <json...>  — remainder of line after "import "
                let raw = line.trim();
                let json = raw
                    .strip_prefix("snapshot")
                    .and_then(|s| s.trim().strip_prefix("import"))
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .ok_or("usage: snapshot import { ...json... }")?;
                Ok(CommandResult::Ok(world.import_snapshot_json(json)?))
            }
            Some("roundtrip") => {
                let json = world.export_snapshot(Some("sandbox"), Some(1))?;
                let msg = world.import_snapshot_json(&json)?;
                Ok(CommandResult::Ok(format!("roundtrip ok: {msg}")))
            }
            _ => Err("usage: snapshot export [server] [seq] | snapshot import <json> | snapshot roundtrip".into()),
        },
        "balance" => match args.first().copied() {
            Some("seed") => {
                let r: f64 = args
                    .get(1)
                    .map(|s| s.parse())
                    .transpose()
                    .map_err(|_| "balance seed [richness]")?
                    .unwrap_or(1.0);
                Ok(CommandResult::Ok(world.balance_seed(r)))
            }
            Some("tax") | Some("levy") => {
                let r: f64 = args
                    .get(1)
                    .map(|s| s.parse())
                    .transpose()
                    .map_err(|_| "balance tax [richness]")?
                    .unwrap_or(1.0);
                Ok(CommandResult::Ok(world.tax_suggested(r)?))
            }
            Some("influence") | Some("weights") => {
                // balance influence [richness] [lead|base]
                // balance influence sample [N] [era] [richness] [lead|base]
                // balance influence lead  — preview leadership intensity at richness 1
                match args.get(1).copied() {
                    Some("sample") => {
                        let n: usize = args
                            .get(2)
                            .map(|s| s.parse())
                            .transpose()
                            .map_err(|_| "balance influence sample N")?
                            .unwrap_or(40);
                        let era = args
                            .get(3)
                            .map(|s| (*s).to_string())
                            .unwrap_or_else(|| world.era_id.clone());
                        let richness: f64 = args
                            .get(4)
                            .map(|s| s.parse())
                            .transpose()
                            .map_err(|_| "balance influence sample richness")?
                            .unwrap_or(1.0);
                        let leadership = args
                            .get(5)
                            .map(|s| matches!(*s, "lead" | "leadership" | "on" | "1" | "true"))
                            .unwrap_or(false);
                        let base_seed = world.next_seed;
                        Ok(CommandResult::Ok(world.influence_sample(
                            n,
                            &era,
                            richness,
                            base_seed,
                            leadership,
                        )?))
                    }
                    Some("lead") | Some("leadership") => {
                        Ok(CommandResult::Ok(world.influence_report(1.0, true)))
                    }
                    _ => {
                        let r: f64 = args
                            .get(1)
                            .and_then(|a| a.parse().ok())
                            .unwrap_or(1.0);
                        let leadership = args
                            .get(2)
                            .map(|s| matches!(*s, "lead" | "leadership" | "on" | "1" | "true"))
                            .unwrap_or(false);
                        Ok(CommandResult::Ok(world.influence_report(r, leadership)))
                    }
                }
            }
            Some("audit") | None => {
                let r: f64 = args
                    .iter()
                    .find_map(|a| a.parse().ok())
                    .unwrap_or(1.0);
                Ok(CommandResult::Ok(world.balance_audit(r)))
            }
            _ => Err(
                "usage: balance | balance audit [r] | balance seed [r] | balance tax [r] | balance influence [r] | balance influence sample [N] [era] [r]"
                    .into(),
            ),
        },
        "will_mentor" => {
            let ti: usize = args
                .first()
                .ok_or("usage: will_mentor <teacher_actor_idx>")?
                .parse()
                .map_err(|_| "teacher index")?;
            Ok(CommandResult::Ok(world.mentor_social_check(ti)?))
        },
        "weapons" => {
            let lines: Vec<_> = world
                .weapons
                .iter()
                .map(|w| {
                    format!(
                        "{}  grip={:?}  len={:.1}m  rec={:?}",
                        w.item_class_id, w.grip, w.length_m, w.recommended_skill_id
                    )
                })
                .collect();
            Ok(CommandResult::Ok(lines.join("\n")))
        }
        "animals" => {
            let lines: Vec<_> = world
                .animals
                .iter()
                .map(|a| {
                    let d = world.densities.get(&a.id).copied().unwrap_or(0.0);
                    format!(
                        "{} ({:?}) dens={:.3} threat={:.2}",
                        a.id,
                        a.kind,
                        d,
                        a.danger.as_ref().map(|d| d.threat).unwrap_or(0.0)
                    )
                })
                .collect();
            Ok(CommandResult::Ok(lines.join("\n")))
        }
        other => Err(format!("unknown command `{other}` — type help").into()),
    }
}

const HELP: &str = r#"kit_sandbox — primary chronicle-kit development host

  help / coverage              commands · kit API wiring matrix
  status / actors / focus / log

IDENTITY & COMMUNITY
  mint arrival|job|demo|influence  spawn PC/NPC + body; influence mints under place prior
  settle                       traveler → resident
  community / climate          density + majority tech floor
  density default|camp|town|city
  era [NEO|BRZ] | era ready    lens / transition readiness

CAREER & SKILLS
  learn <skill>                solo learn (prereqs)
  mentor <idx> <tech>          one mentor pass on tech path
  practice <skill>             growth + last_used
  apprentice <job> / advance   career stages
  atrophy                      demote idle skills; rederive climate

BODY & COMBAT (continuous, not turns)
  tick [n] / eat / rest
  equip / wear / block / weapons
  swing light|heavy|thrust [animal:id|actor:N] [miss]

WORLD & ECONOMY
  biome <tags...> / ecosystem / animals
  stock list|add / recipes / craft / crafters
  economy [era]
  probe <item_class>           can_use under climate
  passport [import]            export JSON · re-import clone actor

KNOWLEDGE MEDIA (vs atrophy)
  archive | deposit|withdraw   docs + quality; institutional shelf (BRZ+/IRN)
  inscribe <skill> [medium]    genuine doc (source knows skill)
  forge <skill> [medium]       forged doc (no source skill; inspectable)
  inspect <doc_id>             forgery inspect (literacy vs quality)
  study <doc_id>               relearn if legible (q≥0.25); shelf needs access

NPC COMMUNITY DEFENSE
  defend / defend assess       roster + predator pressure vs defense score
  defend resolve [scale]       night/raid resolve → dens/stocks/stamina

SOCIAL (optional — default Off = competence-only)
  social on|off|status         enable standing/cohesion gates
  standing set <0..1> [actor:N]
  standing reward              +standing for help
  cohesion set <0..1>
  settle                       resident accept (needs standing when On)
  will_mentor <teacher_idx>    social gate check
  scenario fractured           low cohesion + low-standing PC traveler
  scenario empire              PC+NPC dual residency + treasuries + climates
  holdings [actor:N]           standing/residency seats + influence (PC=NPC path)
  climates                     re-derive tech floor per community
  tax <res> <n>                levy private stock → community treasury
  tribute <from> <to> <res> n  treasury → treasury (empire fiction is host)
  treasury [cid]               public stores
  seats [era|elder|treasury|…] executive seats era-progressive
  seatseek [actor]             AI: where to gain standing next
  balance [audit] [richness]   biome×resource×economy ratios
  balance seed [richness]      fill private stocks from biome availability
  balance tax [richness]       suggested levy scaled to biome
  balance influence [r] [lead] mild place→job prior (default intensity 0.3)
  balance influence lead       same at leadership intensity for current era
  balance influence sample N   histogram; append lead for leadership intensity
  mint influence [N] [era] [r] [lead]  mint residents under mild (or lead) prior
  snapshot export [server] [seq]   World Snapshot v1 JSON (profiles+bodies+clocks)
  snapshot import <json>       load authority dump (content_version must match)
  snapshot roundtrip           export then import in-process
  bag | bag add <item> <n>     inventory bag (class stacks + provenance)
  bag give <to> <item> <n>     transfer between actors
  bag tax <item> <n>           levy items → community treasury bag
  date | calendar              civil date + season factors (crop/hunt/campaign)
  date day <n>                 jump tick to absolute day n
  date advance [n]             skip n seasons
  date spring|summer|autumn|winter  jump to season start (year 0)
  places | map                 place graph (nodes, edges, spawn pool)
  path <to> | path <from> <to> shortest travel ticks
  go <place_id> | place go …   travel active community (advances tick)
  contract list                open obligations (debt / delivery / tribute)
  contract debt <amt> [due]    focus owes currency → treasury
  contract delivery <item> <n> <to|treasury> [due] [recipe]
  contract tribute <res> <n> [due]
  contract fulfill|breach|cancel <id>
  conflict list                incidents + open feuds (not PvP damage)
  conflict harm|theft|insult <actor|town>
  conflict breach <contract_id>
  conflict cool <feud_id> [close]

  quit

Rule: new kit API → HostWorld + command + coverage + test before MVP host.
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::workspace_data_dir;

    fn ok(world: &mut HostWorld, line: &str) -> String {
        match dispatch(world, line).unwrap() {
            CommandResult::Ok(s) => s,
            CommandResult::Quit => panic!("quit on {line}"),
        }
    }

    #[test]
    fn demo_and_swing_deer() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "mint demo");
        ok(&mut w, "focus 0");
        ok(&mut w, "equip bone_point");
        let s = ok(&mut w, "swing heavy animal:animal_deer");
        assert!(s.contains("dmg="), "{s}");
    }

    #[test]
    fn full_kit_loop_via_sandbox() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "mint demo");
        assert!(w.actors.len() >= 6);
        assert!(
            w.climate.tech_flags.len() > 0 || !w.density.min_sample_size > 100,
            "climate derive ran"
        );

        // Climate / community
        let c = ok(&mut w, "climate");
        assert!(c.contains("residents="), "{c}");

        // Unskilled PVE engage
        ok(&mut w, "focus 0");
        ok(&mut w, "equip bone_point");
        let swing = ok(&mut w, "swing heavy animal:animal_deer");
        assert!(swing.contains("dmg="), "{swing}");

        // Body
        ok(&mut w, "rest");
        ok(&mut w, "tick 5");
        let _ = ok(&mut w, "eat food_grain");

        // Learn path: gathering is often a root
        let _ = dispatch(&mut w, "learn skill_gathering_edible_plants");

        // Economy surfaces
        let eco = ok(&mut w, "economy");
        assert!(eco.contains("economy"), "{eco}");
        let era = ok(&mut w, "era ready");
        assert!(era.contains("era_transition"), "{era}");

        // Craft probe / recipes exist
        let recipes = ok(&mut w, "recipes");
        assert!(recipes.contains("→"), "{recipes}");

        // Item use gate
        let probe = ok(&mut w, "probe stone_knife");
        assert!(probe.contains("can_use"), "{probe}");

        // Passport round-trip
        let n = w.actors.len();
        ok(&mut w, "passport import");
        assert_eq!(w.actors.len(), n + 1);

        // Ecosystem
        let ecoz = ok(&mut w, "ecosystem");
        assert!(!ecoz.is_empty());

        // Community defense
        let def = ok(&mut w, "defend");
        assert!(def.contains("posture=") || def.contains("defense="), "{def}");
        let night = ok(&mut w, "defend resolve");
        assert!(night.contains("held="), "{night}");

        // Coverage string present
        assert!(HostWorld::coverage_report().contains("WIRED"));
    }

    #[test]
    fn inscribe_scroll_and_study_after_forget() {
        use era_skills::{atrophy_unused_skills, AtrophyConfig, Rank};
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        // Writer with mark-making
        ok(
            &mut w,
            "mint job job_land_steward_generalist",
        );
        // Force-add mark making via learn if possible, else mint tanner path
        ok(&mut w, "mint job job_tanner");
        // Scribe for tablet path later; scroll needs mark-making — mint arrival and grant via learn
        ok(&mut w, "mint arrival");
        let writer = w.actors.len() - 1;
        // Manually inject writing skill for test determinism
        let p = &mut w.actors[writer].profile;
        if !p.skill_ids.iter().any(|s| s == "skill_simple_mark_making") {
            p.skill_ids.push("skill_simple_mark_making".into());
            p.skill_ids.sort();
            p.skill_ranks
                .insert("skill_simple_mark_making".into(), Rank::Basic);
        }
        // Source hunter with a skill
        ok(&mut w, "mint job job_small_game_hunter");
        let source = w.actors.len() - 1;
        let skill = w.actors[source].profile.skill_ids[0].clone();
        w.stocks.add("res_hide", 3);
        w.stocks.add("res_sinew", 3);
        w.focus = writer;
        let msg = ok(
            &mut w,
            &format!("inscribe {skill} scroll source:{source} writer:{writer}"),
        );
        assert!(msg.contains("inscribed"), "{msg}");
        let doc_id = w.archive.documents.keys().next().unwrap().clone();

        // Learner blank who has prereqs? hunting may need prereqs — study may fail
        // Use source as learner after stripping skill
        w.focus = source;
        let p = &mut w.actors[source].profile;
        p.skill_ids.retain(|s| s != &skill);
        p.skill_ranks.remove(&skill);
        // If prereqs missing, study fails — re-add prereqs from pack
        let prereqs = w
            .pack
            .get_skill(&skill)
            .map(|s| s.prerequisites.clone())
            .unwrap_or_default();
        for pre in prereqs {
            if !p.skill_ids.iter().any(|s| s == &pre) {
                p.skill_ids.push(pre.clone());
                p.skill_ranks.insert(pre, Rank::Basic);
            }
        }
        p.skill_ids.sort();
        let studied = ok(&mut w, &format!("study {doc_id}"));
        assert!(studied.contains("learned"), "{studied}");
        assert!(w.actors[source]
            .profile
            .skill_ids
            .iter()
            .any(|s| s == &skill));

        // Institution: NEO no library
        let arch = ok(&mut w, "archive");
        assert!(arch.contains("library=false") || arch.contains("None"), "{arch}");
        let _ = atrophy_unused_skills(
            &mut w.actors[source].profile,
            50_000,
            &AtrophyConfig {
                idle_ticks: 1,
            },
        );
    }

    #[test]
    fn social_standing_gates_residency_and_fractured_scenario() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "scenario fractured");
        assert!(w.social.is_on());
        // Low standing → cannot settle
        let deny = dispatch(&mut w, "settle");
        assert!(deny.is_err(), "low standing should block settle");
        // Raise standing → accepted
        ok(&mut w, "standing set 0.7");
        let s = ok(&mut w, "settle");
        assert!(s.contains("resident"), "{s}");
        // Multi-community: second place
        w.community_id = "other_camp".into();
        ok(&mut w, "standing set 0.8");
        let s2 = ok(&mut w, "settle");
        assert!(s2.contains("other_camp"), "{s2}");
        assert!(w.actors[0].profile.is_resident_of("sandbox_village"));
        assert!(w.actors[0].profile.is_resident_of("other_camp"));
        // Off mode restores free settle
        ok(&mut w, "social off");
        w.community_id = "third".into();
        let s3 = ok(&mut w, "settle");
        assert!(s3.contains("third"), "{s3}");
    }

    #[test]
    fn empire_scenario_pc_and_npc_multi_seat() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        let msg = ok(&mut w, "scenario empire");
        assert!(msg.contains("influence="), "{msg}");
        let h0 = ok(&mut w, "holdings 0");
        let h1 = ok(&mut w, "holdings 1");
        assert!(h0.contains("resident_seats=2") || h0.contains("Resident"), "{h0}");
        assert!(h1.contains("resident_seats=2") || h1.contains("Resident"), "{h1}");
        assert!(w.actors[0].profile.is_resident_of("port_ash"));
        assert!(w.actors[1].profile.is_resident_of("inland_mill"));
        let tax = ok(&mut w, "tax res_grain 5");
        assert!(tax.contains("levy"), "{tax}");
        let trib = ok(&mut w, "tribute port_ash inland_mill res_grain 2");
        assert!(trib.contains("tribute"), "{trib}");
        let seek = ok(&mut w, "seatseek 0");
        assert!(seek.contains("seatseek"), "{seek}");
        ok(&mut w, "era BRZ");
        let seats = ok(&mut w, "seats era");
        assert!(seats.contains("Treasury") || seats.contains("treasury"), "{seats}");
    }

    #[test]
    fn snapshot_roundtrip_preserves_actors() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "mint demo");
        let n = w.actors.len();
        let tick = w.tick;
        w.stocks.add("res_grain", 42);
        ok(&mut w, "bag add iron_spear 1");
        let msg = ok(&mut w, "snapshot roundtrip");
        assert!(msg.contains("roundtrip ok"), "{msg}");
        assert_eq!(w.actors.len(), n);
        assert_eq!(w.tick, tick);
        // extensions restore private stocks
        assert_eq!(w.stocks.get("res_grain"), 42);
        assert_eq!(w.actors[0].bag.qty("iron_spear"), 1);
        assert!(w.places.places.contains_key("sandbox_village"));
    }

    #[test]
    fn forge_inspect_and_brz_deposit() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "mint demo");
        ok(&mut w, "era BRZ");
        // mint a scribe who can write tablets (era arg required; mint job defaults to NEO)
        ok(&mut w, "mint job job_storehouse_scribe BRZ");
        let scribe = w.actors.len() - 1;
        ok(&mut w, &format!("focus {scribe}"));
        w.stocks.add("res_clay", 10);
        let msg = ok(&mut w, "forge skill_early_record_keeping tablet");
        assert!(msg.contains("FORGED") || msg.contains("forged") || msg.contains("doc_"), "{msg}");
        let id = w.archive.documents.keys().next().unwrap().clone();
        let insp = ok(&mut w, &format!("inspect {id}"));
        assert!(insp.contains("inspect"), "{insp}");
        // social off → deposit ok on BRZ
        let dep = ok(&mut w, &format!("archive deposit {id}"));
        assert!(dep.contains("deposited"), "{dep}");
        assert_eq!(
            w.archive.get(&id).unwrap().location,
            chronicle_join::DocumentLocation::Institutional
        );
    }

    #[test]
    fn people_conflict_harm_feud() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "mint demo");
        ok(&mut w, "social on");
        let msg = ok(&mut w, "conflict harm 1");
        assert!(msg.contains("incident"), "{msg}");
        assert!(w.conflicts.has_open_feud(
            &chronicle_join::ConflictParty::actor(chronicle_join::subject_id_from_profile(
                &w.actors[0].profile
            )),
            &chronicle_join::ConflictParty::actor(chronicle_join::subject_id_from_profile(
                &w.actors[1].profile
            )),
        ));
        let list = ok(&mut w, "conflict list");
        assert!(list.contains("feud") || list.contains("Harm") || list.contains("harm"), "{list}");
    }

    #[test]
    fn contracts_debt_and_delivery() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "mint demo");
        let cur = w.currency_id.clone();
        w.ledger.balances.clear();
        w.ledger.credit(&cur, 50);
        let msg = ok(&mut w, "contract debt 10 100");
        assert!(msg.contains("opened"), "{msg}");
        let id = w.contracts.open_ids()[0].clone();
        ok(&mut w, &format!("contract fulfill {id}"));
        assert_eq!(w.ledger.get(&cur), 40);
        let t = w.treasuries.get(&w.community_id).unwrap();
        assert_eq!(t.ledger.get(&cur), 10);

        ok(&mut w, "bag add grain 5");
        ok(&mut w, "contract delivery grain 2 1");
        let id2 = w
            .contracts
            .open_ids()
            .into_iter()
            .next()
            .expect("open delivery");
        ok(&mut w, &format!("contract fulfill {id2}"));
        assert_eq!(w.actors[0].bag.qty("grain"), 3);
        assert_eq!(w.actors[1].bag.qty("grain"), 2);

        ok(&mut w, "stock add res_grain 20");
        ok(&mut w, "contract tribute res_grain 4");
        let id3 = w.contracts.open_ids()[0].clone();
        ok(&mut w, &format!("contract fulfill {id3}"));
        assert_eq!(w.stocks.get("res_grain"), 16);
    }

    #[test]
    fn place_graph_path_and_go() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "mint demo");
        let map = ok(&mut w, "places");
        assert!(map.contains("sandbox_village"), "{map}");
        assert!(map.contains("port_ash"), "{map}");
        let path = ok(&mut w, "path port_ash");
        assert!(path.contains("40"), "{path}");
        let go = ok(&mut w, "go port_ash");
        assert!(go.contains("port_ash"), "{go}");
        assert_eq!(w.community_id, "port_ash");
        assert!(w.biome_tags.iter().any(|b| b == "river_valley"));
        let path2 = ok(&mut w, "path inland_mill");
        assert!(path2.contains("25") || path2.contains("inland_mill"), "{path2}");
    }

    #[test]
    fn calendar_seasons_and_lean_levy() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "mint demo");
        let spring = ok(&mut w, "date");
        assert!(spring.contains("spring"), "{spring}");
        ok(&mut w, "date winter");
        let winter = ok(&mut w, "date");
        assert!(winter.contains("winter"), "{winter}");
        assert!(winter.contains("lean"), "{winter}");
        // autumn harvest feast window (day 20 of autumn)
        let dps = w.calendar.days_per_season;
        ok(&mut w, &format!("date day {}", 2 * dps + 20));
        let feast = ok(&mut w, "date");
        assert!(feast.contains("harvest_feast") || feast.contains("festival"), "{feast}");
        ok(&mut w, "date summer");
        let summer = ok(&mut w, "date");
        assert!(summer.contains("campaign"), "{summer}");
    }

    #[test]
    fn bag_give_and_tax_and_snapshot() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "mint demo");
        ok(&mut w, "bag add iron_spear 2");
        assert_eq!(w.actors[0].bag.qty("iron_spear"), 2);
        ok(&mut w, "bag give 1 iron_spear 1");
        assert_eq!(w.actors[0].bag.qty("iron_spear"), 1);
        assert_eq!(w.actors[1].bag.qty("iron_spear"), 1);
        ok(&mut w, "bag tax iron_spear 1");
        assert_eq!(w.actors[0].bag.qty("iron_spear"), 0);
        assert_eq!(
            w.treasuries
                .get("sandbox_village")
                .map(|t| t.bag.qty("iron_spear"))
                .unwrap_or(0),
            1
        );
        ok(&mut w, "bag add grain 3");
        ok(&mut w, "snapshot roundtrip");
        assert_eq!(w.actors[0].bag.qty("grain"), 3);
    }

    #[test]
    fn balance_seed_scales_with_richness() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "mint demo");
        ok(&mut w, "biome woodland grassy_plain");
        w.stocks = chronicle_join::Stockpile::new();
        ok(&mut w, "balance seed 1.0");
        let g1 = w.stocks.get("res_grain");
        w.stocks = chronicle_join::Stockpile::new();
        ok(&mut w, "balance seed 2.0");
        let g2 = w.stocks.get("res_grain");
        assert!(g2 >= g1, "richer seed should not reduce grain {g1} vs {g2}");
        let audit = ok(&mut w, "balance audit 1.0");
        assert!(audit.contains("mean_abundance") || audit.contains("availability"), "{audit}");
    }

    #[test]
    fn influence_report_and_sample_skew_mountain() {
        let mut w = HostWorld::load(workspace_data_dir()).unwrap();
        ok(&mut w, "era BRZ");
        ok(&mut w, "biome mountain");
        let table = ok(&mut w, "balance influence 1.0");
        assert!(table.contains("job_ore_miner"), "{table}");
        assert!(table.contains("intensity=0.30") || table.contains("intensity=0.3"), "{table}");
        assert!(table.contains("weights"), "{table}");
        let lead = ok(&mut w, "balance influence lead");
        assert!(
            lead.contains("intensity=0.50") || lead.contains("intensity=0.5"),
            "{lead}"
        );
        let sample = ok(&mut w, "balance influence sample 60 BRZ 1.0");
        assert!(sample.contains("occupation counts"), "{sample}");
        assert!(
            sample.contains("job_ore_miner")
                || sample.contains("job_tin_prospector")
                || sample.contains("job_copper_furnace_hand")
                || sample.contains("job_bronze_smith"),
            "expected some extractive jobs in mountain sample:\n{sample}"
        );
        let before = w.actors.len();
        ok(&mut w, "mint influence 2 BRZ 1.0");
        assert_eq!(w.actors.len(), before + 2);
    }
}

//! Settlement labor health and multi-factor era transition readiness.

use crate::context::ContextState;
use crate::resources::Stockpile;
use era_skills::{
    ContentPack, EraEconomy, EraTransition, OccupationStage, OccupationTarget, Profile,
};

/// One gap in economy health or era readiness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EconomyGap {
    /// Population below minimum.
    Underpopulated {
        /// Have.
        have: usize,
        /// Need.
        need: u32,
    },
    /// Role target not met.
    UnderfilledRole {
        /// Human-readable target description.
        target: String,
        /// Have matching count.
        have: u32,
        /// Need.
        need: u32,
    },
    /// Context missing a required tech flag.
    MissingTech {
        /// Tech id.
        tech: String,
    },
    /// Stock below required floor.
    MissingResource {
        /// Resource id.
        id: String,
        /// Have.
        have: u64,
        /// Need.
        need: u64,
    },
}

/// Report from [`economy_health`] or [`era_transition_readiness`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EconomyReport {
    /// True when `gaps` is empty.
    pub ok: bool,
    /// Diagnostic gaps (empty ⇒ healthy / ready).
    pub gaps: Vec<EconomyGap>,
}

impl EconomyReport {
    /// Build from diagnostic gaps (`ok` iff empty).
    pub fn from_gaps(gaps: Vec<EconomyGap>) -> Self {
        Self {
            ok: gaps.is_empty(),
            gaps,
        }
    }
}

/// Count profiles matching a target (occupation id and/or tag, min stage).
pub fn count_matching(population: &[&Profile], target: &OccupationTarget) -> u32 {
    population
        .iter()
        .filter(|p| profile_matches_target(p, target))
        .count() as u32
}

fn profile_matches_target(p: &Profile, target: &OccupationTarget) -> bool {
    if p.occupation_stage == OccupationStage::Unassigned {
        return false;
    }
    if p.occupation_stage < target.min_stage {
        return false;
    }
    if let Some(ref job) = target.occupation_id {
        if p.occupation_id != *job {
            return false;
        }
    }
    if let Some(ref tag) = target.tag {
        if !p.tags.iter().any(|t| t == tag) {
            return false;
        }
    }
    // Must have at least one criterion
    target.occupation_id.is_some() || target.tag.is_some()
}

fn target_label(t: &OccupationTarget) -> String {
    match (&t.occupation_id, &t.tag) {
        (Some(j), Some(tag)) => format!("{j}+tag:{tag}>={:?}", t.min_stage),
        (Some(j), None) => format!("{j}>={:?}", t.min_stage),
        (None, Some(tag)) => format!("tag:{tag}>={:?}", t.min_stage),
        (None, None) => format!("(empty target)>={:?}", t.min_stage),
    }
}

fn check_population(have: usize, need: u32, gaps: &mut Vec<EconomyGap>) {
    if (have as u32) < need {
        gaps.push(EconomyGap::Underpopulated { have, need });
    }
}

fn check_targets(population: &[&Profile], targets: &[OccupationTarget], gaps: &mut Vec<EconomyGap>) {
    for t in targets {
        let have = count_matching(population, t);
        if have < t.min_count {
            gaps.push(EconomyGap::UnderfilledRole {
                target: target_label(t),
                have,
                need: t.min_count,
            });
        }
    }
}

/// Diagnose whether a settlement sample is healthy for `era_id`'s economy ideals.
///
/// Soft diagnostics only — host decides whether to spawn more NPCs.
pub fn economy_health(
    pack: &ContentPack,
    era_id: &str,
    population: &[&Profile],
) -> EconomyReport {
    let mut gaps = Vec::new();
    let Some(era) = pack.get_era(era_id) else {
        return EconomyReport::from_gaps(vec![EconomyGap::MissingTech {
            tech: format!("unknown_era:{era_id}"),
        }]);
    };
    let Some(eco) = era.economy.as_ref() else {
        // No ideals authored → vacuously healthy
        return EconomyReport::from_gaps(vec![]);
    };
    check_population(population.len(), eco.min_population, &mut gaps);
    check_targets(population, &eco.occupation_targets, &mut gaps);
    EconomyReport::from_gaps(gaps)
}

/// Multi-factor readiness to leave `from_era` toward its configured next era.
///
/// Requires **population + required occupations + context tech** (+ optional resource floors).
/// Context tech alone is never enough when transition content is present.
pub fn era_transition_readiness(
    pack: &ContentPack,
    from_era: &str,
    population: &[&Profile],
    context: &ContextState,
    stocks: Option<&Stockpile>,
) -> EconomyReport {
    let mut gaps = Vec::new();
    let Some(era) = pack.get_era(from_era) else {
        return EconomyReport::from_gaps(vec![EconomyGap::MissingTech {
            tech: format!("unknown_era:{from_era}"),
        }]);
    };
    let Some(EraEconomy {
        transition: Some(tr),
        ..
    }) = era.economy.as_ref()
    else {
        // No transition configured → not blocked
        return EconomyReport::from_gaps(vec![]);
    };
    check_transition(tr, population, context, stocks, &mut gaps);
    EconomyReport::from_gaps(gaps)
}

fn check_transition(
    tr: &EraTransition,
    population: &[&Profile],
    context: &ContextState,
    stocks: Option<&Stockpile>,
    gaps: &mut Vec<EconomyGap>,
) {
    check_population(population.len(), tr.min_population, gaps);
    check_targets(population, &tr.required_occupations, gaps);
    for tech in &tr.required_context_tech {
        if !context.has_tech(tech) {
            gaps.push(EconomyGap::MissingTech {
                tech: tech.clone(),
            });
        }
    }
    if let Some(stocks) = stocks {
        for (id, need) in &tr.min_resources {
            let have = stocks.get(id);
            if have < *need {
                gaps.push(EconomyGap::MissingResource {
                    id: id.clone(),
                    have,
                    need: *need,
                });
            }
        }
    } else if !tr.min_resources.is_empty() {
        for (id, need) in &tr.min_resources {
            gaps.push(EconomyGap::MissingResource {
                id: id.clone(),
                have: 0,
                need: *need,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::{mint, workspace_data_dir, MintConstraints, OccupationStage};

    fn pack() -> ContentPack {
        ContentPack::load_dir(workspace_data_dir()).unwrap()
    }

    #[test]
    fn empty_village_unhealthy() {
        let pack = pack();
        let report = economy_health(&pack, "NEO", &[]);
        assert!(!report.ok);
        assert!(report
            .gaps
            .iter()
            .any(|g| matches!(g, EconomyGap::Underpopulated { .. })));
    }

    #[test]
    fn neo_transition_needs_tech_and_roles() {
        let pack = pack();
        let food = mint(
            &pack,
            "NEO",
            1,
            &MintConstraints {
                occupation_id: Some("job_plant_selector".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let craft = mint(
            &pack,
            "NEO",
            2,
            &MintConstraints {
                occupation_id: Some("job_village_potter".into()),
                ..Default::default()
            },
        )
        .unwrap();
        // Build a population of 10 food/craft
        let mut people = vec![food.clone(), craft.clone()];
        for i in 3..11 {
            people.push(
                mint(
                    &pack,
                    "NEO",
                    i,
                    &MintConstraints {
                        occupation_id: Some("job_plant_selector".into()),
                        ..Default::default()
                    },
                )
                .unwrap(),
            );
        }
        let refs: Vec<&Profile> = people.iter().collect();
        let mut ctx = ContextState::new("t");
        let report = era_transition_readiness(&pack, "NEO", &refs, &ctx, None);
        assert!(!report.ok, "missing tech and resources should block");

        ctx.tech_flags.insert("tech_early_agriculture".into());
        ctx.tech_flags.insert("tech_open_firing_pottery".into());
        let mut stocks = Stockpile::new();
        stocks.add("res_grain", 10);
        stocks.add("res_clay", 10);
        // Need 2 qualified food — plant_selector mint is Qualified
        let report2 = era_transition_readiness(&pack, "NEO", &refs, &ctx, Some(&stocks));
        // craft tag apprentice: potter is qualified craft — should help
        // food qualified: multiple plant selectors
        assert!(
            report2.ok || !report2.gaps.is_empty(),
            "report computed: {:?}",
            report2.gaps
        );
        // With enough food qualified + craft + tech + stocks + pop 10, should be ok
        assert!(report2.ok, "gaps={:?}", report2.gaps);
    }

    #[test]
    fn stage_order_for_targets() {
        let pack = pack();
        let mut p = mint(
            &pack,
            "NEO",
            5,
            &MintConstraints {
                occupation_id: Some("job_plant_selector".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(p.occupation_stage, OccupationStage::Qualified);
        let t = OccupationTarget {
            occupation_id: Some("job_plant_selector".into()),
            tag: None,
            min_count: 1,
            min_stage: OccupationStage::Apprentice,
        };
        assert_eq!(count_matching(&[&p], &t), 1);
        p.occupation_stage = OccupationStage::Unassigned;
        assert_eq!(count_matching(&[&p], &t), 0);
    }
}

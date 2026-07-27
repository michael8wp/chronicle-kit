//! Local community context: density floors + residents-only samples.
//!
//! Context is **never global**. Hosts pass people present in a place; by default
//! only **residents** count toward the majority tech floor so travelers and
//! tiny camps do not invent a civilization.

use crate::context::{
    derive_tech_flags, ContextDeriveConfig, ContextState, DEFAULT_CONTEXT_MIN_FRACTION,
};
use crate::items::{derive_context_item_classes, ItemClassPack};
use era_skills::{residents_of, ContentPack, Profile, ResidencyStatus};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Density rules for deriving a community's context tech floor.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CommunityDensityConfig {
    /// Majority fraction among the **counted** sample (default 0.80).
    pub min_fraction: f64,
    /// Below this many counted people, tech floor is empty (or sparse).
    pub min_sample_size: usize,
    /// Absolute minimum holders of a tech (in addition to fraction).
    /// Default 1 when fraction &gt; 0; raise to e.g. 3 for sturdier floors.
    pub min_holders: usize,
    /// If true (default), only [`ResidencyStatus::Resident`] count.
    pub residents_only: bool,
}

impl Default for CommunityDensityConfig {
    fn default() -> Self {
        Self {
            min_fraction: DEFAULT_CONTEXT_MIN_FRACTION,
            min_sample_size: 5,
            min_holders: 1,
            residents_only: true,
        }
    }
}

impl CommunityDensityConfig {
    /// Standard density profile names (interop / docs).
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "default" => Some(Self::default()),
            "camp" => Some(Self::camp()),
            "town" => Some(Self::town()),
            "city" => Some(Self::city()),
            _ => None,
        }
    }

    /// Small camp: still needs more than a duo to set majority tech.
    pub fn camp() -> Self {
        Self {
            min_fraction: 0.80,
            min_sample_size: 3,
            min_holders: 2,
            residents_only: true,
        }
    }

    /// Strict town floor: need a real population and at least 2 holders.
    pub fn town() -> Self {
        Self {
            min_fraction: 0.80,
            min_sample_size: 8,
            min_holders: 2,
            residents_only: true,
        }
    }

    /// Dense urban majority floor.
    pub fn city() -> Self {
        Self {
            min_fraction: 0.80,
            min_sample_size: 20,
            min_holders: 3,
            residents_only: true,
        }
    }
}

/// Select the sample used for density (residents or all members present).
pub fn community_sample<'a>(
    community_id: &str,
    present: &[&'a Profile],
    density: &CommunityDensityConfig,
) -> Vec<&'a Profile> {
    if density.residents_only {
        residents_of(community_id, present)
    } else {
        present
            .iter()
            .copied()
            .filter(|p| p.membership(community_id).is_some())
            .collect()
    }
}

/// Derive tech flags for a **local community** with density gates.
///
/// - Sample size &lt; `min_sample_size` → **empty** tech set (no invented civilization).
/// - Else each tech needs `holders >= max(ceil(N * min_fraction), min_holders)`.
pub fn derive_community_tech_flags(
    pack: &ContentPack,
    community_id: &str,
    present: &[&Profile],
    density: &CommunityDensityConfig,
) -> BTreeSet<String> {
    let sample = community_sample(community_id, present, density);
    let n = sample.len();
    if n < density.min_sample_size {
        return BTreeSet::new();
    }
    let min_f = if density.min_fraction.is_finite() {
        density.min_fraction.clamp(0.0, 1.0)
    } else {
        DEFAULT_CONTEXT_MIN_FRACTION
    };
    let mut need = ((n as f64) * min_f).ceil() as usize;
    need = need.max(density.min_holders);
    need = need.max(if min_f > 0.0 { 1 } else { 0 });

    let mut out = BTreeSet::new();
    for tech in pack.all_unlockable_techs() {
        let holders = sample
            .iter()
            .filter(|p| pack.profile_unlocks_tech(p, &tech))
            .count();
        if holders >= need {
            out.insert(tech);
        }
    }
    out
}

/// Full local context shell for a community (tech floor + optional item classes).
pub fn derive_community_context(
    pack: &ContentPack,
    community_id: impl Into<String>,
    present: &[&Profile],
    density: &CommunityDensityConfig,
    era_id: Option<String>,
    items: Option<&ItemClassPack>,
) -> ContextState {
    let id = community_id.into();
    let flags = derive_community_tech_flags(pack, &id, present, density);
    let mut ctx = ContextState::new(id);
    ctx.era_id = era_id;
    ctx.set_tech_flags(flags);
    if let Some(items) = items {
        for ic in derive_context_item_classes(items, &ctx) {
            ctx.item_classes.insert(ic);
        }
    }
    ctx
}

/// Convenience: context from an explicit resident slice (no membership filter).
pub fn derive_context_from_residents(
    pack: &ContentPack,
    community_id: impl Into<String>,
    residents: &[&Profile],
    density: &CommunityDensityConfig,
    era_id: Option<String>,
) -> ContextState {
    // Fake membership-free path: treat slice as already filtered sample
    let id = community_id.into();
    let n = residents.len();
    let mut ctx = ContextState::new(&id);
    ctx.era_id = era_id;
    if n < density.min_sample_size {
        return ctx;
    }
    let cfg = ContextDeriveConfig {
        min_fraction: density.min_fraction,
    };
    // Apply min_holders on top of fraction derive
    let mut flags = derive_tech_flags(pack, residents, &cfg);
    let min_f = density.min_fraction.clamp(0.0, 1.0);
    let mut need = ((n as f64) * min_f).ceil() as usize;
    need = need.max(density.min_holders);
    flags.retain(|tech| {
        let holders = residents
            .iter()
            .filter(|p| pack.profile_unlocks_tech(p, tech))
            .count();
        holders >= need
    });
    ctx.set_tech_flags(flags);
    ctx
}

/// Optional roster lines for host UI.
pub fn community_roster_labels(community_id: &str, present: &[&Profile]) -> Vec<String> {
    let mut lines = Vec::new();
    for p in present {
        if let Some(m) = p.membership(community_id) {
            let job = if p.occupation_id.is_empty() {
                "unassigned"
            } else {
                p.occupation_id.as_str()
            };
            lines.push(format!("{} · {} · seed {}", m.display_line(), job, p.seed));
        }
    }
    lines.sort();
    lines
}

/// Summary for host debug / HUD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityPresenceSummary {
    /// Community id.
    pub community_id: String,
    /// Resident count among `present`.
    pub residents: usize,
    /// Traveler count among `present`.
    pub travelers: usize,
    /// Whether sample meets `min_sample_size` for density.
    pub density_ready: bool,
}

/// Count residency and density readiness.
pub fn community_presence_summary(
    community_id: impl Into<String>,
    present: &[&Profile],
    density: &CommunityDensityConfig,
) -> CommunityPresenceSummary {
    let id = community_id.into();
    let mut residents = 0;
    let mut travelers = 0;
    for p in present {
        match p.residency_in(&id) {
            Some(ResidencyStatus::Resident) => residents += 1,
            Some(ResidencyStatus::Traveler) => travelers += 1,
            None => {}
        }
    }
    let counted = if density.residents_only {
        residents
    } else {
        residents + travelers
    };
    CommunityPresenceSummary {
        community_id: id,
        residents,
        travelers,
        density_ready: counted >= density.min_sample_size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::{mint_arrival, mint_background, workspace_data_dir, MintConstraints};

    fn pack() -> ContentPack {
        ContentPack::load_dir(workspace_data_dir()).unwrap()
    }

    #[test]
    fn tiny_camp_empty_floor() {
        let pack = pack();
        let mut a = mint_background(
            &pack,
            "BRZ",
            1,
            &MintConstraints {
                occupation_id: Some("job_bronze_smith".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let mut b = mint_background(
            &pack,
            "BRZ",
            2,
            &MintConstraints {
                occupation_id: Some("job_bronze_smith".into()),
                ..Default::default()
            },
        )
        .unwrap();
        a.become_resident("camp", Some(0));
        b.become_resident("camp", Some(0));
        let dens = CommunityDensityConfig {
            min_sample_size: 5,
            min_holders: 2,
            ..Default::default()
        };
        let flags = derive_community_tech_flags(&pack, "camp", &[&a, &b], &dens);
        assert!(flags.is_empty(), "2 residents < min_sample_size 5");
    }

    #[test]
    fn travelers_excluded_from_density() {
        let pack = pack();
        let mut people = Vec::new();
        for i in 0..8 {
            let mut p = mint_background(
                &pack,
                "BRZ",
                10 + i,
                &MintConstraints {
                    occupation_id: Some("job_bronze_smith".into()),
                    ..Default::default()
                },
            )
            .unwrap();
            if i < 6 {
                p.become_resident("town", Some(0));
            } else {
                p.enter_as_traveler("town", Some(0));
            }
            people.push(p);
        }
        let refs: Vec<&Profile> = people.iter().collect();
        let dens = CommunityDensityConfig {
            min_sample_size: 5,
            min_fraction: 0.80,
            min_holders: 1,
            residents_only: true,
        };
        let sample = community_sample("town", &refs, &dens);
        assert_eq!(sample.len(), 6);
        let flags = derive_community_tech_flags(&pack, "town", &refs, &dens);
        assert!(
            !flags.is_empty(),
            "resident smiths should set some bronze-related floor"
        );
    }

    #[test]
    fn arrival_pc_is_unassigned() {
        let pack = pack();
        let p = mint_arrival(&pack, "NEO", 42).unwrap();
        assert!(p.is_unassigned());
        assert!(p.community_memberships.is_empty());
    }

    #[test]
    fn named_density_presets() {
        assert_eq!(
            CommunityDensityConfig::named("town").unwrap().min_sample_size,
            8
        );
        assert_eq!(
            CommunityDensityConfig::named("city").unwrap().min_holders,
            3
        );
        assert!(CommunityDensityConfig::named("planet").is_none());
    }

    #[test]
    fn two_communities_independent_floors() {
        let pack = pack();
        // Village A: many NEO plant specialists as residents
        let mut a_people = Vec::new();
        for i in 0..10 {
            let mut p = mint_background(
                &pack,
                "NEO",
                100 + i,
                &MintConstraints {
                    occupation_id: Some("job_plant_selector".into()),
                    ..Default::default()
                },
            )
            .unwrap();
            p.become_resident("village_a", Some(0));
            a_people.push(p);
        }
        // Village B: empty travelers only
        let mut traveler = mint_arrival(&pack, "BRZ", 200).unwrap();
        traveler.enter_as_traveler("village_b", Some(0));

        let dens = CommunityDensityConfig::town();
        let refs_a: Vec<&Profile> = a_people.iter().collect();
        let flags_a = derive_community_tech_flags(&pack, "village_a", &refs_a, &dens);
        let flags_b =
            derive_community_tech_flags(&pack, "village_b", &[&traveler], &dens);
        assert!(
            !flags_a.is_empty(),
            "village_a residents should set some ag floor"
        );
        assert!(
            flags_b.is_empty(),
            "village_b has no residents / density → empty floor"
        );
        // Independence: B empty does not clear A
        assert!(!flags_a.is_empty());
    }
}

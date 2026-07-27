//! Optional **standing** + **cohesion** — social access friction (not moral alignment).
//!
//! ## Defaults when the host declines this module
//!
//! - Omit standing maps / pass `SocialMode::Off`  
//! - All access checks behave as **full cooperation** (pre-social kit)  
//! - Residency stays host-driven via [`Profile::become_resident`]  
//! - Density / climate use **one primary community** of residence
//!   ([`primary_community_id`]) when the host does not model multi-place life  
//!
//! ## When enabled
//!
//! - **Standing** (0..1): willingness of a *scope* (community or actor) toward a subject  
//! - **Cohesion** (0..1): how cooperative a *place* is (1 = ideal town)  
//! - **PCs and NPCs** use the same standing path: gain access in many places →
//!   residency in multiple communities → soft **empire / multi-settlement influence**  
//! - Low cohesion → mentor/craft exclusion, defense desertion risk  
//!
//! Not Good/Evil. Not a player meter (hosts choose HUD opacity, same as heritage).

use era_skills::{Profile, ResidencyStatus};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Whether optional social friction is applied.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SocialMode {
    /// Competence-only (legacy kit). Standing/cohesion ignored.
    #[default]
    Off,
    /// Standing + cohesion gates apply.
    On,
}

/// Who the standing is *with*.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum StandingScope {
    /// Standing toward a community (town acceptance).
    Community(String),
    /// Standing with a specific actor (host id or seed string).
    Actor(String),
}

impl StandingScope {
    /// Community scope helper.
    pub fn community(id: impl Into<String>) -> Self {
        Self::Community(id.into())
    }

    /// Actor scope helper.
    pub fn actor(id: impl Into<String>) -> Self {
        Self::Actor(id.into())
    }
}

/// One standing edge: subject has `access` with `scope`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Standing {
    /// Host actor key or `seed:{n}` convention.
    pub subject_id: String,
    /// Community or actor scope.
    pub scope: StandingScope,
    /// Willingness to help / accept (clamped 0..1 at use).
    pub access: f64,
}

impl Standing {
    /// New standing entry.
    pub fn new(subject_id: impl Into<String>, scope: StandingScope, access: f64) -> Self {
        Self {
            subject_id: subject_id.into(),
            scope,
            access: clamp01(access),
        }
    }
}

/// Book of standings for a session (host-owned; kit-shaped).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct StandingBook {
    /// Keyed by `subject\\0scope` for stable lookup.
    #[serde(default)]
    pub by_key: BTreeMap<String, Standing>,
}

fn standing_key(subject_id: &str, scope: &StandingScope) -> String {
    match scope {
        StandingScope::Community(c) => format!("{subject_id}\0c:{c}"),
        StandingScope::Actor(a) => format!("{subject_id}\0a:{a}"),
    }
}

impl StandingBook {
    /// Empty book.
    pub fn new() -> Self {
        Self::default()
    }

    /// Get standing if present.
    pub fn get(&self, subject_id: &str, scope: &StandingScope) -> Option<&Standing> {
        self.by_key.get(&standing_key(subject_id, scope))
    }

    /// Access value or `None` if unset (callers use default full access when Off).
    pub fn access_of(&self, subject_id: &str, scope: &StandingScope) -> Option<f64> {
        self.get(subject_id, scope).map(|s| clamp01(s.access))
    }

    /// Set / upsert standing.
    pub fn set(&mut self, standing: Standing) {
        let k = standing_key(&standing.subject_id, &standing.scope);
        self.by_key.insert(k, standing);
    }

    /// Adjust access by delta (creates entry at 0.5 if missing).
    pub fn adjust(
        &mut self,
        subject_id: impl Into<String>,
        scope: StandingScope,
        delta: f64,
    ) -> f64 {
        let subject_id = subject_id.into();
        let k = standing_key(&subject_id, &scope);
        let entry = self.by_key.entry(k).or_insert_with(|| Standing {
            subject_id: subject_id.clone(),
            scope: scope.clone(),
            access: 0.5,
        });
        entry.access = clamp01(entry.access + delta);
        entry.access
    }

    /// Count entries.
    pub fn len(&self) -> usize {
        self.by_key.len()
    }

    /// Empty?
    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }

    /// All **community** standings for a subject (id ASC).
    pub fn community_standings_for(&self, subject_id: &str) -> Vec<(String, f64)> {
        let prefix = format!("{subject_id}\0c:");
        let mut out = Vec::new();
        for (k, s) in &self.by_key {
            if let Some(cid) = k.strip_prefix(&prefix) {
                out.push((cid.to_string(), clamp01(s.access)));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }
}

/// How embedded a subject is in one community (standing + residency).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum HoldingTier {
    /// No meaningful standing and not a member.
    Stranger,
    /// Some standing; not yet resident.
    Known,
    /// Standing at/above resident threshold (may settle).
    Accepted,
    /// Profile is resident of this community.
    Resident,
}

/// One community where a PC or NPC has standing and/or residency.
///
/// Empire play = many [`CommunityHolding`]s with high tier for the same subject.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CommunityHolding {
    /// Community id.
    pub community_id: String,
    /// Standing access (0 if unknown).
    pub standing: f64,
    /// Whether the profile is a resident there.
    pub is_resident: bool,
    /// Embedding tier.
    pub tier: HoldingTier,
}

/// Classify standing + residency into a holding tier.
pub fn holding_tier(standing: f64, is_resident: bool, resident_threshold: f64) -> HoldingTier {
    if is_resident {
        return HoldingTier::Resident;
    }
    let s = clamp01(standing);
    if s + 1e-9 >= resident_threshold {
        HoldingTier::Accepted
    } else if s >= 0.25 {
        HoldingTier::Known
    } else {
        HoldingTier::Stranger
    }
}

/// List communities where this profile has membership and/or book standing.
///
/// Same function for **PC and NPC** — empire is multi-holding, not a special class.
pub fn list_community_holdings(
    profile: &Profile,
    book: &StandingBook,
    config: &SocialConfig,
) -> Vec<CommunityHolding> {
    let sid = subject_id_from_profile(profile);
    let thr = config.resident_standing_threshold;
    let mut ids: BTreeMap<String, ()> = BTreeMap::new();
    for id in profile.community_memberships.keys() {
        ids.insert(id.clone(), ());
    }
    for (cid, _) in book.community_standings_for(&sid) {
        ids.insert(cid, ());
    }
    let mut out = Vec::new();
    for community_id in ids.keys() {
        let standing = book
            .access_of(&sid, &StandingScope::community(community_id))
            .unwrap_or(0.0);
        let is_resident = profile.is_resident_of(community_id);
        let tier = holding_tier(standing, is_resident, thr);
        out.push(CommunityHolding {
            community_id: community_id.clone(),
            standing,
            is_resident,
            tier,
        });
    }
    out
}

/// Soft multi-settlement influence (not a win condition).
///
/// Sum of standing for each community where tier ≥ Known, with a bonus per
/// residency. Used by hosts for “empire weight,” AI ambition, or HUD — not Core passport.
pub fn empire_influence(profile: &Profile, book: &StandingBook, config: &SocialConfig) -> f64 {
    let mut score = 0.0;
    for h in list_community_holdings(profile, book, config) {
        match h.tier {
            HoldingTier::Stranger => {}
            HoldingTier::Known => score += h.standing * 0.5,
            HoldingTier::Accepted => score += h.standing * 0.85,
            HoldingTier::Resident => score += 1.0 + h.standing * 0.5,
        }
    }
    if !score.is_finite() {
        0.0
    } else {
        score
    }
}

/// Count communities at or above a tier (e.g. Resident for “empire seats”).
pub fn holdings_at_least(
    profile: &Profile,
    book: &StandingBook,
    config: &SocialConfig,
    min_tier: HoldingTier,
) -> usize {
    list_community_holdings(profile, book, config)
        .into_iter()
        .filter(|h| h.tier >= min_tier)
        .count()
}

/// Place-level cooperation (1 = ideal, 0 = fractured).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CommunityCohesion {
    /// Community id.
    pub community_id: String,
    /// Cooperation level 0..1.
    pub cohesion: f64,
    /// Optional free-rider pressure 0..1 (host or derived).
    #[serde(default)]
    pub free_rider_pressure: f64,
    /// Optional fear from raids / predators 0..1.
    #[serde(default)]
    pub fear_pressure: f64,
}

impl CommunityCohesion {
    /// Ideal cooperative place.
    pub fn ideal(community_id: impl Into<String>) -> Self {
        Self {
            community_id: community_id.into(),
            cohesion: 1.0,
            free_rider_pressure: 0.0,
            fear_pressure: 0.0,
        }
    }

    /// Clamped cohesion.
    pub fn cohesion_clamped(&self) -> f64 {
        clamp01(self.cohesion)
    }

    /// Recompute cohesion from pressures (simple blend).
    pub fn recompute_from_pressures(&mut self) {
        let strain = clamp01(self.free_rider_pressure) * 0.55 + clamp01(self.fear_pressure) * 0.45;
        self.cohesion = clamp01(1.0 - strain);
    }
}

/// Tunables for social gates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SocialConfig {
    /// Module on/off.
    pub mode: SocialMode,
    /// Community standing required to become resident when On.
    pub resident_standing_threshold: f64,
    /// Min standing with teacher (or community) to receive mentorship when On.
    pub mentor_access_threshold: f64,
    /// Min standing for commission craft when On.
    pub craft_access_threshold: f64,
    /// Min community standing to be helped as traveler when cohesion is low.
    pub traveler_help_threshold: f64,
    /// Cohesion below this: travelers need standing to get help.
    pub low_cohesion_threshold: f64,
    /// Cohesion multiplier floor for defense (never zero).
    pub defense_cohesion_floor: f64,
    /// Standing gain on successful joint defense / mentor / craft.
    pub standing_gain_help: f64,
    /// Standing loss on desertion / harm events (host).
    pub standing_loss_harm: f64,
}

impl Default for SocialConfig {
    fn default() -> Self {
        Self {
            mode: SocialMode::Off,
            resident_standing_threshold: 0.55,
            mentor_access_threshold: 0.35,
            craft_access_threshold: 0.30,
            traveler_help_threshold: 0.40,
            low_cohesion_threshold: 0.45,
            defense_cohesion_floor: 0.35,
            standing_gain_help: 0.08,
            standing_loss_harm: 0.12,
        }
    }
}

impl SocialConfig {
    /// Enabled social friction with default thresholds.
    pub fn enabled() -> Self {
        Self {
            mode: SocialMode::On,
            ..Default::default()
        }
    }

    /// True when gates apply.
    pub fn is_on(&self) -> bool {
        self.mode == SocialMode::On
    }
}

fn clamp01(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    x.clamp(0.0, 1.0)
}

/// Effective access: full (1.0) when Off or standing missing; else clamped standing.
pub fn effective_access(mode: SocialMode, standing: Option<f64>) -> f64 {
    match mode {
        SocialMode::Off => 1.0,
        SocialMode::On => standing.map(clamp01).unwrap_or(0.5), // unknown → cautious mid
    }
}

/// Subject id convention from profile seed (hosts may use richer ids).
pub fn subject_id_from_profile(profile: &Profile) -> String {
    format!("seed:{}", profile.seed)
}

/// **Primary community of residence** when the host declines multi-community modeling.
///
/// Order: `active_community_id` if resident there → first resident membership (id ASC) →
/// active traveler → first membership → `None`.
pub fn primary_community_id(profile: &Profile) -> Option<String> {
    if let Some(id) = &profile.active_community_id {
        if profile.is_resident_of(id) {
            return Some(id.clone());
        }
    }
    let mut residents: Vec<_> = profile
        .community_memberships
        .iter()
        .filter(|(_, m)| m.status == ResidencyStatus::Resident)
        .map(|(id, _)| id.clone())
        .collect();
    residents.sort();
    if let Some(id) = residents.into_iter().next() {
        return Some(id);
    }
    if let Some(id) = &profile.active_community_id {
        return Some(id.clone());
    }
    profile.community_memberships.keys().next().cloned()
}

/// Whether subject may become **resident** of `community_id`.
///
/// - **Off:** always true (host calls `become_resident` freely).  
/// - **On:** community standing ≥ `resident_standing_threshold`.
pub fn can_accept_as_resident(
    config: &SocialConfig,
    book: &StandingBook,
    subject_id: &str,
    community_id: &str,
) -> bool {
    if !config.is_on() {
        return true;
    }
    let access = book
        .access_of(subject_id, &StandingScope::community(community_id))
        .unwrap_or(0.0);
    access + 1e-9 >= config.resident_standing_threshold
}

/// Promote to resident if standing allows; returns whether accepted.
pub fn try_accept_as_resident(
    config: &SocialConfig,
    book: &StandingBook,
    profile: &mut Profile,
    community_id: &str,
    tick: Option<u64>,
) -> Result<(), SocialDeny> {
    let sid = subject_id_from_profile(profile);
    if !can_accept_as_resident(config, book, &sid, community_id) {
        let have = book
            .access_of(&sid, &StandingScope::community(community_id))
            .unwrap_or(0.0);
        return Err(SocialDeny::StandingTooLow {
            need: config.resident_standing_threshold,
            have,
            scope: format!("community:{community_id}"),
        });
    }
    profile.become_resident(community_id, tick);
    Ok(())
}

/// Why a social gate failed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SocialDeny {
    /// Standing below threshold.
    StandingTooLow {
        /// Required access.
        need: f64,
        /// Actual access.
        have: f64,
        /// Scope label.
        scope: String,
    },
    /// Place cohesion too low for this action without standing.
    CohesionTooLow {
        /// Cohesion value.
        cohesion: f64,
        /// Threshold.
        need: f64,
    },
    /// Traveler excluded under low cohesion.
    TravelerExcluded {
        /// Community id.
        community_id: String,
    },
}

/// Mentor help: teacher willing to teach learner in a community context.
pub fn will_mentor(
    config: &SocialConfig,
    book: &StandingBook,
    cohesion: Option<&CommunityCohesion>,
    teacher: &Profile,
    learner: &Profile,
    community_id: &str,
) -> Result<(), SocialDeny> {
    if !config.is_on() {
        return Ok(());
    }
    let learner_id = subject_id_from_profile(learner);
    // Prefer dyadic standing with teacher; else community standing
    let teacher_key = subject_id_from_profile(teacher);
    let dyadic = book.access_of(&learner_id, &StandingScope::actor(&teacher_key));
    let communal = book.access_of(&learner_id, &StandingScope::community(community_id));
    // Unknown traveler starts low; unknown resident mid (cautious).
    let access = dyadic.or(communal).unwrap_or_else(|| {
        if learner.is_resident_of(community_id) {
            0.55
        } else {
            0.20
        }
    });

    let coh = cohesion.map(|c| c.cohesion_clamped()).unwrap_or(1.0);
    if coh < config.low_cohesion_threshold {
        if !learner.is_resident_of(community_id) && access < config.traveler_help_threshold {
            return Err(SocialDeny::TravelerExcluded {
                community_id: community_id.into(),
            });
        }
    }
    if access + 1e-9 < config.mentor_access_threshold {
        return Err(SocialDeny::StandingTooLow {
            need: config.mentor_access_threshold,
            have: access,
            scope: format!("mentor@{community_id}"),
        });
    }
    Ok(())
}

/// Craft-for-other: crafter willing to work for client.
pub fn will_craft_for(
    config: &SocialConfig,
    book: &StandingBook,
    cohesion: Option<&CommunityCohesion>,
    crafter: &Profile,
    client: &Profile,
    community_id: &str,
) -> Result<(), SocialDeny> {
    if !config.is_on() {
        return Ok(());
    }
    let client_id = subject_id_from_profile(client);
    let crafter_key = subject_id_from_profile(crafter);
    let access = book
        .access_of(&client_id, &StandingScope::actor(&crafter_key))
        .or_else(|| book.access_of(&client_id, &StandingScope::community(community_id)))
        .unwrap_or_else(|| {
            if client.is_resident_of(community_id) {
                0.55
            } else {
                0.20
            }
        });
    let coh = cohesion.map(|c| c.cohesion_clamped()).unwrap_or(1.0);
    if coh < config.low_cohesion_threshold
        && !client.is_resident_of(community_id)
        && access < config.traveler_help_threshold
    {
        return Err(SocialDeny::TravelerExcluded {
            community_id: community_id.into(),
        });
    }
    if access + 1e-9 < config.craft_access_threshold {
        return Err(SocialDeny::StandingTooLow {
            need: config.craft_access_threshold,
            have: access,
            scope: format!("craft@{community_id}"),
        });
    }
    Ok(())
}

/// Multiplier for defense score from place cohesion (Off → 1.0).
pub fn defense_cohesion_multiplier(config: &SocialConfig, cohesion: Option<&CommunityCohesion>) -> f64 {
    if !config.is_on() {
        return 1.0;
    }
    let c = cohesion.map(|x| x.cohesion_clamped()).unwrap_or(1.0);
    c.max(config.defense_cohesion_floor)
}

/// Whether an NPC with defense competence will actually deploy.
///
/// Low cohesion → free-riders (low personal standing with community) sit out.
pub fn will_deploy_defense(
    config: &SocialConfig,
    book: &StandingBook,
    cohesion: Option<&CommunityCohesion>,
    defender: &Profile,
    community_id: &str,
) -> bool {
    if !config.is_on() {
        return true;
    }
    let sid = subject_id_from_profile(defender);
    let access = book
        .access_of(&sid, &StandingScope::community(community_id))
        .unwrap_or(0.55);
    let coh = cohesion.map(|c| c.cohesion_clamped()).unwrap_or(1.0);
    // Ideal town: everyone deploys. Fractured: only invested members.
    if coh >= config.low_cohesion_threshold {
        return access >= 0.25;
    }
    // Low cohesion: require higher standing or residency + mid standing
    if defender.is_resident_of(community_id) {
        access >= 0.40
    } else {
        access >= 0.60
    }
}

/// Bump community standing after helpful acts.
pub fn reward_help(
    config: &SocialConfig,
    book: &mut StandingBook,
    subject_id: &str,
    community_id: &str,
) -> f64 {
    if !config.is_on() {
        return book
            .access_of(subject_id, &StandingScope::community(community_id))
            .unwrap_or(1.0);
    }
    book.adjust(
        subject_id,
        StandingScope::community(community_id),
        config.standing_gain_help,
    )
}

/// Penalize standing after harm / desertion (host events).
pub fn penalize_harm(
    config: &SocialConfig,
    book: &mut StandingBook,
    subject_id: &str,
    community_id: &str,
) -> f64 {
    if !config.is_on() {
        return book
            .access_of(subject_id, &StandingScope::community(community_id))
            .unwrap_or(1.0);
    }
    book.adjust(
        subject_id,
        StandingScope::community(community_id),
        -config.standing_loss_harm,
    )
}

/// Derive free-rider pressure from deploy count vs resident count (0..1).
pub fn free_rider_pressure(residents: usize, deployed: usize) -> f64 {
    if residents == 0 {
        return 0.0;
    }
    let ratio = deployed as f64 / residents as f64;
    // Few deployers among many residents → pressure
    clamp01(1.0 - ratio * 2.0)
}

/// Update cohesion from last defense outcome.
pub fn apply_defense_to_cohesion(
    cohesion: &mut CommunityCohesion,
    held: bool,
    residents: usize,
    deployed: usize,
) {
    cohesion.free_rider_pressure = free_rider_pressure(residents, deployed);
    if held {
        cohesion.fear_pressure = clamp01(cohesion.fear_pressure * 0.85);
    } else {
        cohesion.fear_pressure = clamp01(cohesion.fear_pressure + 0.15);
    }
    cohesion.recompute_from_pressures();
}

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::{mint_arrival, workspace_data_dir, ContentPack};

    #[test]
    fn off_mode_always_accepts_resident() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let mut p = mint_arrival(&pack, "NEO", 1).unwrap();
        let book = StandingBook::new();
        let cfg = SocialConfig::default(); // Off
        assert!(can_accept_as_resident(&cfg, &book, "seed:1", "village_a"));
        try_accept_as_resident(&cfg, &book, &mut p, "village_a", Some(1)).unwrap();
        assert!(p.is_resident_of("village_a"));
    }

    #[test]
    fn on_mode_requires_standing_for_residency() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let mut p = mint_arrival(&pack, "NEO", 2).unwrap();
        p.enter_as_traveler("village_a", Some(0));
        let mut book = StandingBook::new();
        let cfg = SocialConfig::enabled();
        let sid = subject_id_from_profile(&p);
        assert!(try_accept_as_resident(&cfg, &book, &mut p, "village_a", Some(1)).is_err());
        book.set(Standing::new(
            &sid,
            StandingScope::community("village_a"),
            0.7,
        ));
        try_accept_as_resident(&cfg, &book, &mut p, "village_a", Some(2)).unwrap();
        assert!(p.is_resident_of("village_a"));
    }

    #[test]
    fn multi_community_memberships_supported() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let mut p = mint_arrival(&pack, "NEO", 3).unwrap();
        let cfg = SocialConfig::default(); // Off → free residency
        let book = StandingBook::new();
        try_accept_as_resident(&cfg, &book, &mut p, "town_a", Some(1)).unwrap();
        try_accept_as_resident(&cfg, &book, &mut p, "town_b", Some(2)).unwrap();
        assert!(p.is_resident_of("town_a"));
        assert!(p.is_resident_of("town_b"));
        // Primary follows active (last become_resident sets active)
        assert_eq!(primary_community_id(&p).as_deref(), Some("town_b"));
    }

    #[test]
    fn low_cohesion_excludes_traveler_mentor() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let teacher = mint_arrival(&pack, "NEO", 4).unwrap();
        let mut learner = mint_arrival(&pack, "NEO", 5).unwrap();
        learner.enter_as_traveler("c1", Some(0));
        let cfg = SocialConfig::enabled();
        let book = StandingBook::new();
        let coh = CommunityCohesion {
            community_id: "c1".into(),
            cohesion: 0.2,
            free_rider_pressure: 0.8,
            fear_pressure: 0.5,
        };
        let err = will_mentor(&cfg, &book, Some(&coh), &teacher, &learner, "c1");
        assert!(err.is_err());
    }

    #[test]
    fn primary_community_prefers_resident_active() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let mut p = mint_arrival(&pack, "NEO", 6).unwrap();
        p.become_resident("home", Some(1));
        p.enter_as_traveler("road", Some(2));
        // active is road (traveler); primary should still prefer resident home
        assert_eq!(primary_community_id(&p).as_deref(), Some("home"));
    }

    #[test]
    fn pc_and_npc_multi_community_empire_holdings() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let mut pc = mint_arrival(&pack, "NEO", 10).unwrap();
        let mut npc = mint_arrival(&pack, "NEO", 11).unwrap();
        let cfg = SocialConfig::enabled();
        let mut book = StandingBook::new();
        let pc_id = subject_id_from_profile(&pc);
        let npc_id = subject_id_from_profile(&npc);
        for (sid, town, access) in [
            (&pc_id, "port", 0.8),
            (&pc_id, "inland", 0.7),
            (&npc_id, "port", 0.65),
            (&npc_id, "hillfort", 0.9),
        ] {
            book.set(Standing::new(sid, StandingScope::community(town), access));
        }
        try_accept_as_resident(&cfg, &book, &mut pc, "port", Some(1)).unwrap();
        try_accept_as_resident(&cfg, &book, &mut pc, "inland", Some(2)).unwrap();
        try_accept_as_resident(&cfg, &book, &mut npc, "port", Some(1)).unwrap();
        try_accept_as_resident(&cfg, &book, &mut npc, "hillfort", Some(2)).unwrap();

        let pc_h = list_community_holdings(&pc, &book, &cfg);
        let npc_h = list_community_holdings(&npc, &book, &cfg);
        assert_eq!(holdings_at_least(&pc, &book, &cfg, HoldingTier::Resident), 2);
        assert_eq!(holdings_at_least(&npc, &book, &cfg, HoldingTier::Resident), 2);
        assert!(empire_influence(&pc, &book, &cfg) >= 2.0);
        assert!(empire_influence(&npc, &book, &cfg) >= 2.0);
        assert!(pc_h.iter().any(|h| h.community_id == "port" && h.is_resident));
        assert!(npc_h.iter().any(|h| h.community_id == "hillfort"));
    }
}

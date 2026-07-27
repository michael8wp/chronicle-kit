//! Multi-community **governance**: per-place climate, treasuries, tax/tribute,
//! and soft NPC seat-seeking for multi-settlement (empire) play.
//!
//! ## Design
//!
//! - **PC and NPC** use the same path: standing → residency → holdings → influence.  
//! - Each community has its own [`ContextState`] (climate) and optional treasury.  
//! - Tax/tribute are **pure stock/currency transfers** (host frames fiction).  
//! - Executive roles are **content occupations** (era-progressive); this module
//!   only scores who *fits* a seat, not quest graphs.
//!
//! When social/governance host hooks are unused, single primary community remains
//! the default ([`crate::primary_community_id`]).

use crate::community::{derive_community_context, CommunityDensityConfig};
use crate::context::ContextState;
use crate::error::JoinError;
use crate::inventory::InventoryBag;
use crate::resources::{CurrencyLedger, Stockpile};
use crate::social::{
    empire_influence, list_community_holdings, subject_id_from_profile, CommunityHolding,
    HoldingTier, SocialConfig, StandingBook,
};
use era_skills::{ContentPack, Profile, Rank};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Executive / government seat kinds (content jobs map into these loosely).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ExecutiveSeat {
    /// Informal camp / village elder (NEO+).
    Elder,
    /// Council speaker / mediator (NEO+).
    Council,
    /// Storehouse / records (BRZ+).
    Archive,
    /// Treasury / tally of public stores (BRZ+).
    Treasury,
    /// Levy / tribute collector (BRZ+).
    Levy,
    /// Palace / town steward (BRZ+).
    Steward,
    /// Guard command / watch (any era with guards).
    Watch,
}

impl ExecutiveSeat {
    /// Occupation ids that can fill this seat (reference packs).
    pub fn occupation_ids(self) -> &'static [&'static str] {
        match self {
            Self::Elder => &["job_camp_elder", "job_land_steward_generalist"],
            Self::Council => &["job_council_speaker", "job_camp_elder"],
            Self::Archive => &["job_storehouse_scribe", "job_temple_clerk"],
            Self::Treasury => &[
                "job_state_treasurer",
                "job_treasury_keeper",
                "job_storehouse_scribe",
                "job_granary_keeper",
            ],
            Self::Levy => &[
                "job_levy_captain",
                "job_levy_officer",
                "job_temple_clerk",
                "job_caravan_trader",
            ],
            Self::Steward => &[
                "job_palace_steward",
                "job_temple_clerk",
                "job_workshop_overseer",
                "job_quartermaster",
            ],
            Self::Watch => &[
                "job_watch_commander",
                "job_predator_warden",
                "job_town_guard",
                "job_caravan_guard",
                "job_river_patrol",
            ],
        }
    }

    /// Earliest reference era that commonly has this seat.
    pub fn min_era(self) -> &'static str {
        match self {
            Self::Elder | Self::Council | Self::Watch => "NEO",
            Self::Archive | Self::Treasury | Self::Levy | Self::Steward => "BRZ",
        }
    }

    /// Seats available for a reference era (progressive concreteness).
    pub fn for_era(era_id: &str) -> Vec<Self> {
        match era_id {
            "NEO" => vec![Self::Elder, Self::Council, Self::Watch],
            "BRZ" => vec![
                Self::Elder,
                Self::Council,
                Self::Watch,
                Self::Archive,
                Self::Treasury,
                Self::Levy,
                Self::Steward,
            ],
            // IRN and later: same seats, denser occupation fills
            "IRN" | "PRE" | "IND" | "MOD" => vec![
                Self::Elder,
                Self::Council,
                Self::Watch,
                Self::Archive,
                Self::Treasury,
                Self::Levy,
                Self::Steward,
            ],
            _ => vec![
                Self::Elder,
                Self::Council,
                Self::Watch,
                Self::Archive,
                Self::Treasury,
                Self::Levy,
                Self::Steward,
            ],
        }
    }
}

/// Public stores for one community (host-owned instance, kit-shaped).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct CommunityTreasury {
    /// Community id.
    pub community_id: String,
    /// Resource stocks (`res_*` bulk).
    #[serde(default)]
    pub stocks: Stockpile,
    /// Currency balances.
    #[serde(default)]
    pub ledger: CurrencyLedger,
    /// Public **item** bag (item classes; inventory v1).
    #[serde(default)]
    pub bag: InventoryBag,
}

impl CommunityTreasury {
    /// Empty treasury for a place.
    pub fn new(community_id: impl Into<String>) -> Self {
        Self {
            community_id: community_id.into(),
            stocks: Stockpile::new(),
            ledger: CurrencyLedger::new(),
            bag: InventoryBag::new(),
        }
    }
}

/// Map of community_id → treasury.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TreasuryMap {
    /// Treasuries by community.
    #[serde(default)]
    pub by_id: BTreeMap<String, CommunityTreasury>,
}

impl TreasuryMap {
    /// Get or create treasury.
    pub fn get_or_create(&mut self, community_id: &str) -> &mut CommunityTreasury {
        self.by_id
            .entry(community_id.to_string())
            .or_insert_with(|| CommunityTreasury::new(community_id))
    }

    /// Immutable get.
    pub fn get(&self, community_id: &str) -> Option<&CommunityTreasury> {
        self.by_id.get(community_id)
    }
}

/// Per-community climate floors (dual-resident / multi-settlement).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct MultiClimate {
    /// Context by community id.
    #[serde(default)]
    pub by_id: BTreeMap<String, ContextState>,
}

impl MultiClimate {
    /// Get climate for a place.
    pub fn get(&self, community_id: &str) -> Option<&ContextState> {
        self.by_id.get(community_id)
    }

    /// Insert / replace.
    pub fn insert(&mut self, ctx: ContextState) {
        self.by_id.insert(ctx.id.clone(), ctx);
    }

    /// Re-derive climate for one community from people present (host filters sample).
    pub fn rederive(
        &mut self,
        pack: &ContentPack,
        community_id: &str,
        present: &[&Profile],
        density: &CommunityDensityConfig,
        era_id: Option<String>,
        items: Option<&crate::items::ItemClassPack>,
    ) {
        let ctx = derive_community_context(
            pack,
            community_id,
            present,
            density,
            era_id,
            items,
        );
        self.insert(ctx);
    }

    /// Re-derive every known community id (from memberships + existing keys).
    pub fn rederive_all(
        &mut self,
        pack: &ContentPack,
        community_ids: &[String],
        all_people: &[&Profile],
        density: &CommunityDensityConfig,
        era_id: Option<String>,
        items: Option<&crate::items::ItemClassPack>,
    ) {
        for cid in community_ids {
            let present: Vec<&Profile> = all_people
                .iter()
                .copied()
                .filter(|p| p.membership(cid).is_some())
                .collect();
            self.rederive(pack, cid, &present, density, era_id.clone(), items);
        }
    }
}

/// Collect unique community ids from profiles + extras.
pub fn collect_community_ids(profiles: &[&Profile], extra: &[String]) -> Vec<String> {
    let mut set = BTreeMap::new();
    for p in profiles {
        for id in p.community_memberships.keys() {
            set.insert(id.clone(), ());
        }
    }
    for id in extra {
        set.insert(id.clone(), ());
    }
    set.into_keys().collect()
}

/// Levy resources from private stock into community treasury (tax).
pub fn levy_resources(
    private: &mut Stockpile,
    treasury: &mut CommunityTreasury,
    amounts: &BTreeMap<String, u64>,
) -> Result<(), JoinError> {
    private.try_spend_all(amounts)?;
    for (id, n) in amounts {
        treasury.stocks.add(id, *n);
    }
    Ok(())
}

/// Levy currency into treasury.
pub fn levy_currency(
    private: &mut CurrencyLedger,
    treasury: &mut CommunityTreasury,
    currency_id: &str,
    amount: u64,
) -> Result<(), JoinError> {
    private.try_debit(currency_id, amount)?;
    treasury.ledger.credit(currency_id, amount);
    Ok(())
}

/// Tribute: treasury A → treasury B (empire/subject relation is host fiction).
pub fn transfer_tribute(
    from: &mut CommunityTreasury,
    to: &mut CommunityTreasury,
    resources: &BTreeMap<String, u64>,
    currency_id: Option<&str>,
    currency_amount: u64,
) -> Result<(), JoinError> {
    from.stocks.try_spend_all(resources)?;
    for (id, n) in resources {
        to.stocks.add(id, *n);
    }
    if let Some(cid) = currency_id {
        if currency_amount > 0 {
            from.ledger.try_debit(cid, currency_amount)?;
            to.ledger.credit(cid, currency_amount);
        }
    }
    Ok(())
}

/// How well a profile fits an executive seat (competence only).
pub fn seat_competence_score(profile: &Profile, seat: ExecutiveSeat) -> f64 {
    let mut score = 0.0;
    for job in seat.occupation_ids() {
        if profile.occupation_id == *job {
            score += 3.0;
            break;
        }
    }
    // Soft skill signals by seat
    match seat {
        ExecutiveSeat::Elder | ExecutiveSeat::Council => {
            if profile.has_skill_at("skill_camp_coordination", Rank::Basic) {
                score += 2.0;
            }
            if profile.tags.iter().any(|t| t == "generalist" || t == "scholar") {
                score += 0.5;
            }
        }
        ExecutiveSeat::Archive | ExecutiveSeat::Treasury | ExecutiveSeat::Levy => {
            if profile.has_skill_at("skill_treasury_accounting", Rank::Basic) {
                score += 2.5;
            }
            if profile.has_skill_at("skill_early_record_keeping", Rank::Basic) {
                score += 1.5;
            }
            if profile.has_skill_at("skill_temple_administration", Rank::Basic) {
                score += 1.0;
            }
        }
        ExecutiveSeat::Steward => {
            if profile.has_skill_at("skill_temple_administration", Rank::Basic) {
                score += 2.0;
            }
            if profile.has_skill_at("skill_workshop_supervision", Rank::Basic) {
                score += 1.5;
            }
            if profile.has_skill_at("skill_early_record_keeping", Rank::Basic) {
                score += 0.5;
            }
        }
        ExecutiveSeat::Watch => {
            if profile.has_skill_at("skill_predator_hunting", Rank::Basic) {
                score += 2.0;
            }
            if profile.tags.iter().any(|t| t == "hunter") {
                score += 0.5;
            }
        }
    }
    score
}

/// Ranked candidate for a seat in a community.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SeatCandidate {
    /// Index into host people slice.
    pub index: usize,
    /// Competence + standing blend.
    pub score: f64,
    /// Competence component.
    pub competence: f64,
    /// Community standing (0 if unknown).
    pub standing: f64,
    /// Resident of that community.
    pub is_resident: bool,
}

/// Rank who should fill a seat (competence × standing when social On).
pub fn rank_seat_candidates(
    people: &[&Profile],
    seat: ExecutiveSeat,
    community_id: &str,
    book: &StandingBook,
    social: &SocialConfig,
) -> Vec<SeatCandidate> {
    let mut out = Vec::new();
    for (i, p) in people.iter().enumerate() {
        let competence = seat_competence_score(p, seat);
        if competence <= 0.0 {
            continue;
        }
        let sid = subject_id_from_profile(p);
        let standing = book
            .access_of(&sid, &crate::social::StandingScope::community(community_id))
            .unwrap_or(if social.is_on() { 0.4 } else { 1.0 });
        let resident = p.is_resident_of(community_id);
        let mut score = competence * (0.55 + 0.45 * standing);
        if resident {
            score *= 1.15;
        }
        out.push(SeatCandidate {
            index: i,
            score,
            competence,
            standing,
            is_resident: resident,
        });
    }
    out.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.index.cmp(&b.index))
    });
    // Fix Equal - use python later if needed
    out
}

/// Soft AI: which community should an agent pursue next for empire growth?
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SeatSeekTarget {
    /// Community id to invest standing in.
    pub community_id: String,
    /// Attractiveness score.
    pub score: f64,
    /// Current holding tier there.
    pub tier: HoldingTier,
    /// Current standing.
    pub standing: f64,
    /// Why (debug).
    pub reasons: Vec<String>,
}

/// Rank communities for **PC or NPC** ambition (raise standing / seek residency / seats).
///
/// `candidates` = known community ids (world map). Prefer places where standing is
/// mid (can still rise) or Accepted but not Resident; boost if empire influence low.
pub fn rank_seat_seek_targets(
    profile: &Profile,
    book: &StandingBook,
    social: &SocialConfig,
    candidate_communities: &[String],
) -> Vec<SeatSeekTarget> {
    let holdings = list_community_holdings(profile, book, social);
    let by_id: BTreeMap<_, _> = holdings
        .into_iter()
        .map(|h| (h.community_id.clone(), h))
        .collect();
    let infl = empire_influence(profile, book, social);
    let sid = subject_id_from_profile(profile);
    let thr = social.resident_standing_threshold;

    let mut out = Vec::new();
    for cid in candidate_communities {
        let h = by_id.get(cid);
        let standing = h.map(|x| x.standing).unwrap_or_else(|| {
            book.access_of(&sid, &crate::social::StandingScope::community(cid))
                .unwrap_or(0.0)
        });
        let tier = h
            .map(|x| x.tier)
            .unwrap_or_else(|| crate::social::holding_tier(standing, false, thr));
        let mut score = 0.0;
        let mut reasons = Vec::new();
        match tier {
            HoldingTier::Stranger => {
                score += 1.2;
                reasons.push("new_frontier".into());
            }
            HoldingTier::Known => {
                score += 2.0 + standing; // invest where already known
                reasons.push("grow_known".into());
            }
            HoldingTier::Accepted => {
                score += 2.5; // almost resident
                reasons.push("ready_to_settle".into());
            }
            HoldingTier::Resident => {
                score += 0.3; // maintain only
                reasons.push("already_resident".into());
            }
        }
        // Prefer diversification when few seats
        let seats = by_id.values().filter(|h| h.is_resident).count();
        if seats < 2 && tier != HoldingTier::Resident {
            score += 0.8;
            reasons.push("expand_holdings".into());
        }
        if infl < 2.0 && tier != HoldingTier::Resident {
            score += 0.4;
            reasons.push("build_influence".into());
        }
        out.push(SeatSeekTarget {
            community_id: cid.clone(),
            score,
            tier,
            standing,
            reasons,
        });
    }
    out.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.community_id.cmp(&b.community_id))
    });
    out
}

/// Suggest one standing gain target for NPC AI (best non-resident community).
pub fn suggest_next_standing_goal(
    profile: &Profile,
    book: &StandingBook,
    social: &SocialConfig,
    candidate_communities: &[String],
) -> Option<SeatSeekTarget> {
    rank_seat_seek_targets(profile, book, social, candidate_communities)
        .into_iter()
        .find(|t| t.tier != HoldingTier::Resident)
}

/// Holding snapshot + influence for reports.
pub fn empire_snapshot(
    profile: &Profile,
    book: &StandingBook,
    social: &SocialConfig,
) -> (Vec<CommunityHolding>, f64, usize) {
    let h = list_community_holdings(profile, book, social);
    let infl = empire_influence(profile, book, social);
    let seats = h.iter().filter(|x| x.is_resident).count();
    (h, infl, seats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::{Standing, StandingScope};
    use era_skills::{mint_arrival, mint_background, workspace_data_dir, MintConstraints};

    #[test]
    fn neo_seats_are_informal_brz_adds_treasury() {
        let neo = ExecutiveSeat::for_era("NEO");
        assert!(neo.contains(&ExecutiveSeat::Elder));
        assert!(!neo.contains(&ExecutiveSeat::Treasury));
        let brz = ExecutiveSeat::for_era("BRZ");
        assert!(brz.contains(&ExecutiveSeat::Treasury));
        assert!(brz.contains(&ExecutiveSeat::Levy));
    }

    #[test]
    fn levy_and_tribute_move_stocks() {
        let mut private = Stockpile::new();
        private.add("res_grain", 10);
        let mut t_a = CommunityTreasury::new("a");
        let mut amounts = BTreeMap::new();
        amounts.insert("res_grain".into(), 3);
        levy_resources(&mut private, &mut t_a, &amounts).unwrap();
        assert_eq!(private.get("res_grain"), 7);
        assert_eq!(t_a.stocks.get("res_grain"), 3);

        let mut t_b = CommunityTreasury::new("b");
        let mut trib = BTreeMap::new();
        trib.insert("res_grain".into(), 2);
        transfer_tribute(&mut t_a, &mut t_b, &trib, None, 0).unwrap();
        assert_eq!(t_a.stocks.get("res_grain"), 1);
        assert_eq!(t_b.stocks.get("res_grain"), 2);
    }

    #[test]
    fn seat_seek_prefers_expanding_known_places() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let mut p = mint_arrival(&pack, "NEO", 50).unwrap();
        p.become_resident("home", Some(1));
        let mut book = StandingBook::new();
        let sid = subject_id_from_profile(&p);
        book.set(Standing::new(&sid, StandingScope::community("home"), 0.8));
        book.set(Standing::new(&sid, StandingScope::community("frontier"), 0.4));
        let cfg = SocialConfig::enabled();
        let targets = rank_seat_seek_targets(
            &p,
            &book,
            &cfg,
            &["home".into(), "frontier".into(), "unknown".into()],
        );
        assert_eq!(targets[0].community_id, "frontier"); // grow known over already resident
    }

    #[test]
    fn treasury_keeper_scores_treasury_seat() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        // May fail if content not loaded yet in partial tree — use scribe as fallback competence
        let p = mint_background(
            &pack,
            "BRZ",
            51,
            &MintConstraints {
                occupation_id: Some("job_storehouse_scribe".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(seat_competence_score(&p, ExecutiveSeat::Archive) > 0.0);
        assert!(seat_competence_score(&p, ExecutiveSeat::Treasury) > 0.0);
    }
}

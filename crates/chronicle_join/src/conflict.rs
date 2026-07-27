//! **People-conflict v1** — host-reported incidents + social fallout + feuds.
//!
//! ## Interview locks
//!
//! - **Incident hooks**, not multipass PvP tables (combat stays XR/desktop hosts)  
//! - Host reports **after** harm/theft/breach/insult  
//! - Kinds: **harm**, **theft**, **breach**, **insult**  
//! - Fallout: **standing** + **cohesion** + **feud record** (no auto-arrest)  
//! - Authority-local book; parties = actor `subject_id` or community `place_id`  
//!
//! Distinct from: animal community defense (`defense`), body damage (`vital_graph`),
//! contract state alone (`contracts` — breach can *feed* an incident).

use crate::error::JoinError;
use crate::social::{
    SocialConfig, StandingBook, StandingScope, CommunityCohesion,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Who is involved in an incident / feud.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ConflictParty {
    /// Actor vs community.
    pub kind: ConflictPartyKind,
    /// `subject_id` (`seed:N`) or `place_id`.
    pub id: String,
}

/// Party kind.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ConflictPartyKind {
    /// Person.
    Actor,
    /// Place / community.
    Community,
}

impl ConflictParty {
    /// Actor party.
    pub fn actor(subject_id: impl Into<String>) -> Self {
        Self {
            kind: ConflictPartyKind::Actor,
            id: subject_id.into(),
        }
    }

    /// Community party.
    pub fn community(place_id: impl Into<String>) -> Self {
        Self {
            kind: ConflictPartyKind::Community,
            id: place_id.into(),
        }
    }

    fn key(&self) -> String {
        match self.kind {
            ConflictPartyKind::Actor => format!("a:{}", self.id),
            ConflictPartyKind::Community => format!("c:{}", self.id),
        }
    }
}

/// Canonical unordered pair key for feuds (sorted endpoints).
fn feud_pair_key(a: &ConflictParty, b: &ConflictParty) -> String {
    let mut pair = [a.key(), b.key()];
    pair.sort();
    format!("{}\0{}", pair[0], pair[1])
}

/// Incident kind (v1 set).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ConflictKind {
    /// Assault / injury (host combat already applied body damage).
    Harm,
    /// Theft of goods / stocks.
    Theft,
    /// Contract repudiation / overdue breach.
    Breach,
    /// Social slight (standing-only flavor).
    Insult,
}

impl ConflictKind {
    /// Default severity in \[0, 1\] when host does not override.
    pub fn default_severity(self) -> f64 {
        match self {
            Self::Insult => 0.25,
            Self::Breach => 0.40,
            Self::Theft => 0.55,
            Self::Harm => 0.70,
        }
    }
}

/// One recorded incident.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConflictIncident {
    /// `i1`, …
    pub id: String,
    /// Kind.
    pub kind: ConflictKind,
    /// Initiator / offender.
    pub actor: ConflictParty,
    /// Target / victim.
    pub target: ConflictParty,
    /// Where it happened.
    #[serde(default)]
    pub place_id: Option<String>,
    /// World tick.
    pub tick: u64,
    /// Severity 0..1 (scales fallout).
    pub severity: f64,
    /// Optional contract id (breach).
    #[serde(default)]
    pub contract_id: Option<String>,
    /// Linked feud id if any.
    #[serde(default)]
    pub feud_id: Option<String>,
}

/// Open or historical feud between two parties.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Feud {
    /// `f1`, …
    pub id: String,
    /// Endpoint A (sorted key order not required for display).
    pub a: ConflictParty,
    /// Endpoint B.
    pub b: ConflictParty,
    /// Opened tick.
    pub opened_tick: u64,
    /// Last activity tick.
    pub last_tick: u64,
    /// Heat 0..1 (rises with incidents).
    pub heat: f64,
    /// Still active.
    pub open: bool,
    /// Last incident id.
    #[serde(default)]
    pub last_incident_id: Option<String>,
}

impl Feud {
    /// Whether `party` is an endpoint.
    pub fn involves(&self, party: &ConflictParty) -> bool {
        &self.a == party || &self.b == party
    }
}

/// Fallout applied (or skipped when social Off).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConflictFallout {
    /// Incident id.
    pub incident_id: String,
    /// Feud id if opened/updated.
    pub feud_id: Option<String>,
    /// Community standing after adjust (offender @ place), if any.
    pub community_standing: Option<f64>,
    /// Dyadic standing after adjust (offender @ victim actor), if any.
    pub dyadic_standing: Option<f64>,
    /// Cohesion after adjust, if place cohesion touched.
    pub cohesion: Option<f64>,
    /// Whether social mode applied deltas.
    pub social_applied: bool,
}

/// Authority-local conflict book.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ConflictBook {
    /// Incidents by id.
    #[serde(default)]
    pub incidents: BTreeMap<String, ConflictIncident>,
    /// Feuds by id.
    #[serde(default)]
    pub feuds: BTreeMap<String, Feud>,
    /// pair_key → feud id for open feuds.
    #[serde(default)]
    pub feud_by_pair: BTreeMap<String, String>,
    /// Next id.
    #[serde(default)]
    pub next_id: u64,
}

impl ConflictBook {
    /// Empty.
    pub fn new() -> Self {
        Self::default()
    }

    fn alloc(&mut self, prefix: &str) -> String {
        self.next_id = self.next_id.saturating_add(1);
        format!("{prefix}{}", self.next_id)
    }

    /// Open feuds involving a party id string (actor or community id).
    pub fn feuds_involving(&self, party_id: &str) -> Vec<&Feud> {
        self.feuds
            .values()
            .filter(|f| f.open && (f.a.id == party_id || f.b.id == party_id))
            .collect()
    }

    /// Whether an open feud exists between two parties.
    pub fn has_open_feud(&self, a: &ConflictParty, b: &ConflictParty) -> bool {
        let k = feud_pair_key(a, b);
        self.feud_by_pair
            .get(&k)
            .and_then(|id| self.feuds.get(id))
            .map(|f| f.open)
            .unwrap_or(false)
    }

    /// Cool/close a feud (host reconciliation).
    pub fn cool_feud(&mut self, feud_id: &str, at_tick: u64, close: bool) -> Result<&Feud, JoinError> {
        let f = self
            .feuds
            .get_mut(feud_id)
            .ok_or_else(|| JoinError::Other(format!("unknown feud `{feud_id}`")))?;
        f.heat = (f.heat * 0.5).clamp(0.0, 1.0);
        f.last_tick = at_tick;
        if close || f.heat < 0.08 {
            f.open = false;
            f.heat = 0.0;
            let k = feud_pair_key(&f.a, &f.b);
            self.feud_by_pair.remove(&k);
        }
        Ok(self.feuds.get(feud_id).unwrap())
    }

    fn touch_feud(
        &mut self,
        a: &ConflictParty,
        b: &ConflictParty,
        tick: u64,
        severity: f64,
        incident_id: &str,
    ) -> Option<String> {
        if a == b {
            return None;
        }
        // Only open/heat feud for meaningful severity
        if severity < 0.35 {
            // insult-level: heat existing only
            let k = feud_pair_key(a, b);
            if let Some(id) = self.feud_by_pair.get(&k).cloned() {
                if let Some(f) = self.feuds.get_mut(&id) {
                    f.heat = (f.heat + severity * 0.25).clamp(0.0, 1.0);
                    f.last_tick = tick;
                    f.last_incident_id = Some(incident_id.into());
                    return Some(id);
                }
            }
            return None;
        }
        let k = feud_pair_key(a, b);
        if let Some(id) = self.feud_by_pair.get(&k).cloned() {
            if let Some(f) = self.feuds.get_mut(&id) {
                f.open = true;
                f.heat = (f.heat + severity * 0.35).clamp(0.0, 1.0);
                f.last_tick = tick;
                f.last_incident_id = Some(incident_id.into());
                return Some(id);
            }
        }
        let id = self.alloc("f");
        let feud = Feud {
            id: id.clone(),
            a: a.clone(),
            b: b.clone(),
            opened_tick: tick,
            last_tick: tick,
            heat: severity.clamp(0.0, 1.0),
            open: true,
            last_incident_id: Some(incident_id.into()),
        };
        self.feuds.insert(id.clone(), feud);
        self.feud_by_pair.insert(k, id.clone());
        Some(id)
    }
}

fn clamp01(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    x.clamp(0.0, 1.0)
}

/// Report a people-conflict incident and apply social fallout.
///
/// - Always records the incident.  
/// - Opens/heats a feud when severity warrants.  
/// - When [`SocialConfig`] is On: community standing loss for offender at `place_id`,
///   dyadic standing loss if target is an actor, cohesion strain if provided.  
/// - Does **not** apply body damage or move inventory (host already did / will).
pub fn report_incident(
    book: &mut ConflictBook,
    social: &SocialConfig,
    standings: &mut StandingBook,
    cohesion: Option<&mut CommunityCohesion>,
    kind: ConflictKind,
    actor: ConflictParty,
    target: ConflictParty,
    place_id: Option<String>,
    tick: u64,
    severity: Option<f64>,
    contract_id: Option<String>,
) -> Result<ConflictFallout, JoinError> {
    if actor == target {
        return Err(JoinError::Other(
            "conflict actor and target must differ".into(),
        ));
    }
    let severity = clamp01(severity.unwrap_or_else(|| kind.default_severity()));
    let id = book.alloc("i");
    let feud_id = book.touch_feud(&actor, &target, tick, severity, &id);

    let incident = ConflictIncident {
        id: id.clone(),
        kind,
        actor: actor.clone(),
        target: target.clone(),
        place_id: place_id.clone(),
        tick,
        severity,
        contract_id,
        feud_id: feud_id.clone(),
    };
    book.incidents.insert(id.clone(), incident);

    let mut fallout = ConflictFallout {
        incident_id: id,
        feud_id,
        community_standing: None,
        dyadic_standing: None,
        cohesion: None,
        social_applied: false,
    };

    if !social.is_on() {
        return Ok(fallout);
    }
    fallout.social_applied = true;

    let loss = social.standing_loss_harm * severity;

    // Offender loses standing in the place of the incident (if known)
    if let Some(ref pid) = place_id {
        if actor.kind == ConflictPartyKind::Actor {
            let v = standings.adjust(
                &actor.id,
                StandingScope::community(pid),
                -loss,
            );
            fallout.community_standing = Some(v);
        }
    }

    // Dyadic: offender's standing with victim actor drops (victim scope toward offender's access is host-facing "trust")
    // Kit standing is "scope toward subject" — we lower subject's access with scope=victim (will_mentor style dyadic).
    if target.kind == ConflictPartyKind::Actor && actor.kind == ConflictPartyKind::Actor {
        let v = standings.adjust(
            &actor.id,
            StandingScope::actor(&target.id),
            -loss,
        );
        fallout.dyadic_standing = Some(v);
        // Also lower victim's standing toward offender slightly (fear/anger) — smaller
        let _ = standings.adjust(
            &target.id,
            StandingScope::actor(&actor.id),
            -loss * 0.5,
        );
    }

    if let Some(coh) = cohesion {
        if place_id.as_deref() == Some(coh.community_id.as_str())
            || place_id.is_none()
        {
            // Fear pressure up → recompute cohesion
            coh.fear_pressure = clamp01(coh.fear_pressure + severity * 0.15);
            coh.recompute_from_pressures();
            fallout.cohesion = Some(coh.cohesion);
        }
    }

    Ok(fallout)
}

/// Convenience: breach incident from a contract id string.
pub fn report_contract_breach(
    book: &mut ConflictBook,
    social: &SocialConfig,
    standings: &mut StandingBook,
    cohesion: Option<&mut CommunityCohesion>,
    obligor: ConflictParty,
    obligee: ConflictParty,
    place_id: Option<String>,
    tick: u64,
    contract_id: impl Into<String>,
) -> Result<ConflictFallout, JoinError> {
    report_incident(
        book,
        social,
        standings,
        cohesion,
        ConflictKind::Breach,
        obligor,
        obligee,
        place_id,
        tick,
        None,
        Some(contract_id.into()),
    )
}

/// Severity for host combat damage (maps damage roughly into 0..1).
pub fn severity_from_damage(damage: f64) -> f64 {
    if !damage.is_finite() || damage <= 0.0 {
        return ConflictKind::Insult.default_severity();
    }
    clamp01(damage / 40.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::SocialConfig;

    #[test]
    fn harm_opens_feud_and_hurts_standing_when_social_on() {
        let mut book = ConflictBook::new();
        let social = SocialConfig::enabled();
        let mut standings = StandingBook::new();
        standings.set(crate::social::Standing::new(
            "seed:1",
            StandingScope::community("town"),
            0.8,
        ));
        let mut coh = CommunityCohesion::ideal("town");
        let f = report_incident(
            &mut book,
            &social,
            &mut standings,
            Some(&mut coh),
            ConflictKind::Harm,
            ConflictParty::actor("seed:1"),
            ConflictParty::actor("seed:2"),
            Some("town".into()),
            10,
            None,
            None,
        )
        .unwrap();
        assert!(f.social_applied);
        assert!(f.feud_id.is_some());
        assert!(book.has_open_feud(
            &ConflictParty::actor("seed:1"),
            &ConflictParty::actor("seed:2")
        ));
        let st = standings
            .access_of("seed:1", &StandingScope::community("town"))
            .unwrap();
        assert!(st < 0.8, "standing after harm {st}");
        assert!(coh.cohesion < 1.0);
    }

    #[test]
    fn insult_may_not_open_feud() {
        let mut book = ConflictBook::new();
        let social = SocialConfig::default(); // Off
        let mut standings = StandingBook::new();
        let f = report_incident(
            &mut book,
            &social,
            &mut standings,
            None,
            ConflictKind::Insult,
            ConflictParty::actor("seed:1"),
            ConflictParty::actor("seed:2"),
            Some("town".into()),
            1,
            None,
            None,
        )
        .unwrap();
        assert!(!f.social_applied);
        assert!(f.feud_id.is_none());
        assert_eq!(book.incidents.len(), 1);
    }

    #[test]
    fn breach_links_contract() {
        let mut book = ConflictBook::new();
        let social = SocialConfig::default();
        let mut standings = StandingBook::new();
        let f = report_contract_breach(
            &mut book,
            &social,
            &mut standings,
            None,
            ConflictParty::actor("seed:1"),
            ConflictParty::community("port_ash"),
            Some("port_ash".into()),
            5,
            "c3",
        )
        .unwrap();
        let inc = book.incidents.get(&f.incident_id).unwrap();
        assert_eq!(inc.kind, ConflictKind::Breach);
        assert_eq!(inc.contract_id.as_deref(), Some("c3"));
        assert!(f.feud_id.is_some()); // severity 0.4 opens feud
    }
}

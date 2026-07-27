//! **World Snapshot v1** — authority-oriented world dump for hosts / multiplayer.
//!
//! ## Interview locks (v1)
//!
//! - Goal: **multiplayer authority dump** (resume sim state, not only a passport).  
//! - Versioning (agent choice): **`world_snapshot_schema_version` + `content_version`** —
//!   reject unknown schema; optional exact content_version match on import.  
//! - Actor key: **`profile.seed` + content_version** (host may alias).  
//! - Required payload: **profiles + bodies + active community** (+ authority clocks).  
//! - **v1.1 additive:** optional `inventory` on each actor (item-class bags).  
//! - **Extensions v1:** typed economy/social/places/contracts/… via [`SnapshotExtensionsV1`].
//!
//! Hosts may still put extra keys in `extensions`; unknown keys are ignored on typed parse.

use crate::calendar::CalendarConfig;
use crate::conflict::ConflictBook;
use crate::contracts::ContractBook;
use crate::ecosystem::AnimalDensities;
use crate::error::JoinError;
use crate::governance::TreasuryMap;
use crate::inventory::InventoryBag;
use crate::knowledge::KnowledgeArchive;
use crate::place::PlaceGraph;
use crate::resources::{CurrencyLedger, Stockpile};
use crate::social::{CommunityCohesion, SocialConfig, StandingBook};
use era_skills::Profile;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use vital_graph::BodyState;

/// Current world snapshot document schema version.
pub const WORLD_SNAPSHOT_SCHEMA_VERSION: u32 = 1;

/// Version of the typed [`SnapshotExtensionsV1`] payload.
pub const SNAPSHOT_EXTENSIONS_VERSION: u32 = 1;

/// Multiplayer / host authority metadata.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SnapshotAuthority {
    /// Host server or shard id (opaque). Logical places are **not** encoded here.
    ///
    /// Multiplayer import may **require** a non-empty value
    /// ([`AuthorityImportPolicy::RequireServerId`]).
    #[serde(default)]
    pub server_id: Option<String>,
    /// Monotonic snapshot sequence on that server.
    #[serde(default)]
    pub snapshot_seq: Option<u64>,
    /// Wall clock when taken (unix ms); optional.
    #[serde(default)]
    pub taken_unix_ms: Option<u64>,
}

/// How strictly to validate authority fields on snapshot import.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthorityImportPolicy {
    /// Sandbox / single-player: `server_id` optional.
    #[default]
    Lenient,
    /// Multiplayer authority dump: non-empty `authority.server_id` required.
    RequireServerId,
}

/// One actor in the authority dump.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SnapshotActor {
    /// Host display label.
    pub label: String,
    /// PC vs background NPC.
    pub is_player: bool,
    /// Living identity (`seed` is stable key with content_version).
    pub profile: Profile,
    /// Continuous body.
    pub body: BodyState,
    /// Equipped weapon class (host combat).
    #[serde(default)]
    pub weapon_class_id: Option<String>,
    /// Shield class if any.
    #[serde(default)]
    pub shield_class_id: Option<String>,
    /// Armor class ids.
    #[serde(default)]
    pub armor_class_ids: Vec<String>,
    /// Blocking stance.
    #[serde(default)]
    pub block_held: bool,
    /// Portable item bag (inventory v1.1).
    #[serde(default)]
    pub inventory: InventoryBag,
}

/// World Snapshot v1 document.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorldSnapshot {
    /// Breaking shape version (must be [`WORLD_SNAPSHOT_SCHEMA_VERSION`] on import).
    pub world_snapshot_schema_version: u32,
    /// Pack content version at dump time.
    pub content_version: String,
    /// Sim / atrophy clock.
    pub world_tick: u64,
    /// Era lens.
    pub era_id: String,
    /// Active community for density / climate defaults.
    pub active_community_id: String,
    /// Focused actor index.
    pub focus: usize,
    /// Next mint seed (authority continuity).
    #[serde(default)]
    pub next_seed: u64,
    /// Next skill-document id counter.
    #[serde(default)]
    pub next_doc: u64,
    /// Place biomes (ecology continuity).
    #[serde(default)]
    pub biome_tags: Vec<String>,
    /// All actors (profiles + bodies).
    pub actors: Vec<SnapshotActor>,
    /// Multiplayer authority metadata.
    #[serde(default)]
    pub authority: SnapshotAuthority,
    /// Forward-compatible bag (serde_json object).
    #[serde(default)]
    pub extensions: Value,
}

/// Snapshot load/export errors.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SnapshotError {
    /// Unsupported schema version.
    #[error("unsupported world_snapshot_schema_version {got} (supported {supported})")]
    UnsupportedSchema {
        /// Document version.
        got: u32,
        /// Implementation supports this.
        supported: u32,
    },
    /// content_version mismatch when required.
    #[error("content_version mismatch: snapshot={snapshot}, expected={expected}")]
    ContentVersionMismatch {
        /// Snapshot field.
        snapshot: String,
        /// Host pack version.
        expected: String,
    },
    /// JSON parse / structural.
    #[error("world snapshot parse: {0}")]
    Parse(String),
    /// Focus out of range or empty actors when focus set.
    #[error("invalid focus {focus} for {n} actors")]
    InvalidFocus {
        /// Focus index.
        focus: usize,
        /// Actor count.
        n: usize,
    },
    /// Multiplayer import requires a non-empty `authority.server_id`.
    #[error("multiplayer import requires authority.server_id")]
    MissingServerId,
    /// Other.
    #[error("{0}")]
    Other(String),
}

impl From<JoinError> for SnapshotError {
    fn from(e: JoinError) -> Self {
        SnapshotError::Other(e.to_string())
    }
}

/// Build a v1 snapshot from authority fields.
pub fn export_world_snapshot(
    content_version: impl Into<String>,
    world_tick: u64,
    era_id: impl Into<String>,
    active_community_id: impl Into<String>,
    focus: usize,
    next_seed: u64,
    next_doc: u64,
    biome_tags: Vec<String>,
    actors: Vec<SnapshotActor>,
    authority: SnapshotAuthority,
    extensions: Value,
) -> Result<WorldSnapshot, SnapshotError> {
    let n = actors.len();
    if n > 0 && focus >= n {
        return Err(SnapshotError::InvalidFocus { focus, n });
    }
    if n == 0 && focus != 0 {
        return Err(SnapshotError::InvalidFocus { focus, n: 0 });
    }
    Ok(WorldSnapshot {
        world_snapshot_schema_version: WORLD_SNAPSHOT_SCHEMA_VERSION,
        content_version: content_version.into(),
        world_tick,
        era_id: era_id.into(),
        active_community_id: active_community_id.into(),
        focus: if n == 0 { 0 } else { focus },
        next_seed,
        next_doc,
        biome_tags,
        actors,
        authority,
        extensions,
    })
}

/// Validate schema version and optional content_version; return snapshot.
///
/// Uses [`AuthorityImportPolicy::Lenient`] (`server_id` optional). For multiplayer
/// authority restore, use [`import_world_snapshot_with`] +
/// [`AuthorityImportPolicy::RequireServerId`].
pub fn import_world_snapshot(
    snapshot: WorldSnapshot,
    expected_content_version: Option<&str>,
) -> Result<WorldSnapshot, SnapshotError> {
    import_world_snapshot_with(
        snapshot,
        expected_content_version,
        AuthorityImportPolicy::Lenient,
    )
}

/// Import with an explicit authority policy (multiplayer vs sandbox).
pub fn import_world_snapshot_with(
    snapshot: WorldSnapshot,
    expected_content_version: Option<&str>,
    authority_policy: AuthorityImportPolicy,
) -> Result<WorldSnapshot, SnapshotError> {
    if snapshot.world_snapshot_schema_version != WORLD_SNAPSHOT_SCHEMA_VERSION {
        return Err(SnapshotError::UnsupportedSchema {
            got: snapshot.world_snapshot_schema_version,
            supported: WORLD_SNAPSHOT_SCHEMA_VERSION,
        });
    }
    if let Some(exp) = expected_content_version {
        if snapshot.content_version != exp {
            return Err(SnapshotError::ContentVersionMismatch {
                snapshot: snapshot.content_version,
                expected: exp.to_string(),
            });
        }
    }
    if matches!(authority_policy, AuthorityImportPolicy::RequireServerId) {
        let ok = snapshot
            .authority
            .server_id
            .as_ref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
        if !ok {
            return Err(SnapshotError::MissingServerId);
        }
    }
    let n = snapshot.actors.len();
    if n > 0 && snapshot.focus >= n {
        return Err(SnapshotError::InvalidFocus {
            focus: snapshot.focus,
            n,
        });
    }
    // Soft check: profile content_version should match document when present
    for a in &snapshot.actors {
        if a.profile.content_version != snapshot.content_version {
            // allow but do not hard-fail — multiplayer may migrate per-actor later
        }
    }
    Ok(snapshot)
}

/// Serialize snapshot to JSON string.
pub fn world_snapshot_to_json(snapshot: &WorldSnapshot) -> Result<String, SnapshotError> {
    serde_json::to_string_pretty(snapshot).map_err(|e| SnapshotError::Parse(e.to_string()))
}

/// Parse snapshot JSON.
pub fn world_snapshot_from_json(json: &str) -> Result<WorldSnapshot, SnapshotError> {
    serde_json::from_str(json).map_err(|e| SnapshotError::Parse(e.to_string()))
}

/// Parse + import with optional content_version check (lenient authority).
pub fn load_world_snapshot_json(
    json: &str,
    expected_content_version: Option<&str>,
) -> Result<WorldSnapshot, SnapshotError> {
    let raw = world_snapshot_from_json(json)?;
    import_world_snapshot(raw, expected_content_version)
}

/// Parse + import with multiplayer authority policy available.
pub fn load_world_snapshot_json_with(
    json: &str,
    expected_content_version: Option<&str>,
    authority_policy: AuthorityImportPolicy,
) -> Result<WorldSnapshot, SnapshotError> {
    let raw = world_snapshot_from_json(json)?;
    import_world_snapshot_with(raw, expected_content_version, authority_policy)
}

/// Stable actor key string from profile (seed + content_version).
pub fn actor_key(profile: &Profile) -> String {
    format!("seed:{}@{}", profile.seed, profile.content_version)
}

/// Optional authority state carried in [`WorldSnapshot::extensions`] (v1).
///
/// All fields optional so partial dumps and older clients remain loadable.
/// Core snapshot still resumes profiles/bodies without this bag.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SnapshotExtensionsV1 {
    /// Must be [`SNAPSHOT_EXTENSIONS_VERSION`] when present as a full bag.
    #[serde(default = "default_ext_version")]
    pub snapshot_extensions_version: u32,
    /// Private / settlement stockpile.
    #[serde(default)]
    pub stocks: Option<Stockpile>,
    /// Household / session currency ledger.
    #[serde(default)]
    pub ledger: Option<CurrencyLedger>,
    /// Default currency id for the ledger.
    #[serde(default)]
    pub currency_id: Option<String>,
    /// Authority-local place graph.
    #[serde(default)]
    pub places: Option<PlaceGraph>,
    /// Per-community treasuries.
    #[serde(default)]
    pub treasuries: Option<TreasuryMap>,
    /// Civil calendar config (tick remains on core).
    #[serde(default)]
    pub calendar: Option<CalendarConfig>,
    /// Contracts book.
    #[serde(default)]
    pub contracts: Option<ContractBook>,
    /// People-conflict incidents + feuds.
    #[serde(default)]
    pub conflicts: Option<ConflictBook>,
    /// Skill documents archive.
    #[serde(default)]
    pub archive: Option<KnowledgeArchive>,
    /// Social mode + thresholds.
    #[serde(default)]
    pub social: Option<SocialConfig>,
    /// Standing book.
    #[serde(default)]
    pub standings: Option<StandingBook>,
    /// Active place cohesion.
    #[serde(default)]
    pub cohesion: Option<CommunityCohesion>,
    /// Ecosystem densities by animal id.
    #[serde(default)]
    pub densities: Option<AnimalDensities>,
}

fn default_ext_version() -> u32 {
    SNAPSHOT_EXTENSIONS_VERSION
}

impl SnapshotExtensionsV1 {
    /// Empty bag with version stamp.
    pub fn new() -> Self {
        Self {
            snapshot_extensions_version: SNAPSHOT_EXTENSIONS_VERSION,
            ..Default::default()
        }
    }

    /// Serialize to JSON value for [`WorldSnapshot::extensions`].
    pub fn to_value(&self) -> Result<Value, SnapshotError> {
        serde_json::to_value(self).map_err(|e| SnapshotError::Parse(e.to_string()))
    }

    /// Parse from extensions value. Unknown extra keys ignored by serde.
    ///
    /// Returns `None` if value is null/empty object without version.
    pub fn from_value(value: &Value) -> Result<Option<Self>, SnapshotError> {
        if value.is_null() {
            return Ok(None);
        }
        if let Some(obj) = value.as_object() {
            if obj.is_empty() {
                return Ok(None);
            }
            // Host-only notes without our version: try parse if version present or stocks/places
            if !obj.contains_key("snapshot_extensions_version")
                && !obj.contains_key("stocks")
                && !obj.contains_key("places")
                && !obj.contains_key("contracts")
                && !obj.contains_key("archive")
            {
                // e.g. { "note": "..." } — ignore
                return Ok(None);
            }
        }
        let ext: SnapshotExtensionsV1 =
            serde_json::from_value(value.clone()).map_err(|e| SnapshotError::Parse(e.to_string()))?;
        if ext.snapshot_extensions_version > SNAPSHOT_EXTENSIONS_VERSION {
            return Err(SnapshotError::Other(format!(
                "unsupported snapshot_extensions_version {} (max {})",
                ext.snapshot_extensions_version, SNAPSHOT_EXTENSIONS_VERSION
            )));
        }
        Ok(Some(ext))
    }
}

/// Convenience: pack extensions from parts (all optional).
#[allow(clippy::too_many_arguments)]
pub fn pack_snapshot_extensions(
    stocks: Option<&Stockpile>,
    ledger: Option<&CurrencyLedger>,
    currency_id: Option<&str>,
    places: Option<&PlaceGraph>,
    treasuries: Option<&TreasuryMap>,
    calendar: Option<&CalendarConfig>,
    contracts: Option<&ContractBook>,
    conflicts: Option<&ConflictBook>,
    archive: Option<&KnowledgeArchive>,
    social: Option<&SocialConfig>,
    standings: Option<&StandingBook>,
    cohesion: Option<&CommunityCohesion>,
    densities: Option<&AnimalDensities>,
) -> Result<Value, SnapshotError> {
    let ext = SnapshotExtensionsV1 {
        snapshot_extensions_version: SNAPSHOT_EXTENSIONS_VERSION,
        stocks: stocks.cloned(),
        ledger: ledger.cloned(),
        currency_id: currency_id.map(|s| s.into()),
        places: places.cloned(),
        treasuries: treasuries.cloned(),
        calendar: calendar.cloned(),
        contracts: contracts.cloned(),
        conflicts: conflicts.cloned(),
        archive: archive.cloned(),
        social: social.cloned(),
        standings: standings.cloned(),
        cohesion: cohesion.cloned(),
        densities: densities.cloned(),
    };
    ext.to_value()
}

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::{mint_arrival, workspace_data_dir, ContentPack};
    use vital_graph::{BodyState, ChannelLimits, Channels, PassiveRates};

    fn empty_body() -> BodyState {
        BodyState::new(
            Channels {
                health: 100.0,
                stamina: 100.0,
                hunger: 0.0,
                thirst: 0.0,
                fatigue: 0.0,
            },
            ChannelLimits {
                max_health: 100.0,
                max_stamina: 100.0,
                max_hunger: 100.0,
                max_thirst: 100.0,
                max_fatigue: 100.0,
            },
            PassiveRates {
                hunger_per_tick: 0.0,
                thirst_per_tick: 0.0,
                fatigue_per_tick: 0.0,
                stamina_regen_per_tick: 0.0,
                starvation_health_damage: 0.0,
                hunger_damage_threshold: 100.0,
            },
            true,
            0,
        )
    }

    #[test]
    fn round_trip_authority_snapshot() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let p = mint_arrival(&pack, "NEO", 99).unwrap();
        let actors = vec![SnapshotActor {
            label: "you".into(),
            is_player: true,
            profile: p,
            body: empty_body(),
            weapon_class_id: Some("stone_knife".into()),
            shield_class_id: None,
            armor_class_ids: vec![],
            block_held: false,
            inventory: InventoryBag::new(),
        }];
        let snap = export_world_snapshot(
            pack.content_version(),
            42,
            "NEO",
            "village_a",
            0,
            1000,
            1,
            vec!["woodland".into()],
            actors,
            SnapshotAuthority {
                server_id: Some("auth-1".into()),
                snapshot_seq: Some(7),
                taken_unix_ms: Some(1_700_000_000_000),
            },
            Value::Null,
        )
        .unwrap();
        let json = world_snapshot_to_json(&snap).unwrap();
        let loaded = load_world_snapshot_json(&json, Some(pack.content_version())).unwrap();
        assert_eq!(loaded.world_tick, 42);
        assert_eq!(loaded.actors.len(), 1);
        assert_eq!(loaded.authority.snapshot_seq, Some(7));
        assert_eq!(
            actor_key(&loaded.actors[0].profile),
            format!("seed:99@{}", pack.content_version())
        );
        // multiplayer policy accepts present server_id
        import_world_snapshot_with(
            loaded.clone(),
            Some(pack.content_version()),
            AuthorityImportPolicy::RequireServerId,
        )
        .unwrap();
    }

    #[test]
    fn extensions_v1_round_trip() {
        let mut stocks = crate::resources::Stockpile::new();
        stocks.add("res_grain", 9);
        let mut places = crate::place::PlaceGraph::sandbox_demo();
        places.upsert_place(crate::place::PlaceNode::settlement(
            "extra_camp",
            ["woodland".to_string()],
        ));
        let val = pack_snapshot_extensions(
            Some(&stocks),
            None,
            Some("currency_token"),
            Some(&places),
            None,
            Some(&crate::calendar::CalendarConfig::standard()),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let ext = SnapshotExtensionsV1::from_value(&val).unwrap().unwrap();
        assert_eq!(ext.snapshot_extensions_version, SNAPSHOT_EXTENSIONS_VERSION);
        assert_eq!(ext.stocks.unwrap().get("res_grain"), 9);
        assert!(ext.places.unwrap().places.contains_key("sandbox_village"));
        assert_eq!(ext.currency_id.as_deref(), Some("currency_token"));
        // host-only note ignored
        assert!(SnapshotExtensionsV1::from_value(&serde_json::json!({"note": "x"}))
            .unwrap()
            .is_none());
    }

    #[test]
    fn multiplayer_import_requires_server_id() {
        let snap = export_world_snapshot(
            "0.5.0",
            0,
            "NEO",
            "spawn_a",
            0,
            0,
            0,
            vec![],
            vec![],
            SnapshotAuthority::default(),
            Value::Null,
        )
        .unwrap();
        let err = import_world_snapshot_with(
            snap,
            None,
            AuthorityImportPolicy::RequireServerId,
        )
        .unwrap_err();
        assert_eq!(err, SnapshotError::MissingServerId);
    }

    #[test]
    fn reject_wrong_schema() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let mut snap = export_world_snapshot(
            pack.content_version(),
            0,
            "NEO",
            "c",
            0,
            0,
            0,
            vec![],
            vec![],
            SnapshotAuthority::default(),
            Value::Null,
        )
        .unwrap();
        snap.world_snapshot_schema_version = 99;
        let err = import_world_snapshot(snap, None).unwrap_err();
        assert!(matches!(err, SnapshotError::UnsupportedSchema { .. }));
    }

    #[test]
    fn reject_content_version_mismatch() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let snap = export_world_snapshot(
            pack.content_version(),
            0,
            "NEO",
            "c",
            0,
            0,
            0,
            vec![],
            vec![],
            SnapshotAuthority::default(),
            Value::Null,
        )
        .unwrap();
        let err = import_world_snapshot(snap, Some("0.0.0")).unwrap_err();
        assert!(matches!(err, SnapshotError::ContentVersionMismatch { .. }));
    }
}

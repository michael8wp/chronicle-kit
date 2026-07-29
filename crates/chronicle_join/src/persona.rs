//! **Persona anchors** — generic, system-agnostic personality hooks for hosts.
//!
//! ## Design locks
//!
//! - Kit provides **anchors** (tags, axes, stress, opaque payload) so any generator
//!   (PDS, custom tables, industry pipelines) can attach without forking Core.  
//! - **Kit never depends on a specific generator** (no PDS types here).  
//! - Generators / hosts **may** depend on kit (`Profile`, mint, spawn).  
//! - Optional everywhere: empty anchors = “no personality layer.”  
//!
//! See `docs/standard/persona-anchors-v1.md` for the NPC spawn sequence.

use era_skills::Profile;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use vital_graph::BodyState;

use crate::inventory::InventoryBag;
use crate::spawn::ActionAllowList;

/// Well-known axis name prefixes (hosts may use others freely).
pub mod axis {
    /// HEXACO-style openness (example industry-aligned name).
    pub const OPENNESS: &str = "hexaco.openness";
    /// HEXACO-style conscientiousness.
    pub const CONSCIENTIOUSNESS: &str = "hexaco.conscientiousness";
    /// HEXACO-style extraversion.
    pub const EXTRAVERSION: &str = "hexaco.extraversion";
    /// HEXACO-style agreeableness.
    pub const AGREEABLENESS: &str = "hexaco.agreeableness";
    /// HEXACO-style emotionality.
    pub const EMOTIONALITY: &str = "hexaco.emotionality";
    /// HEXACO-style honesty-humility.
    pub const HONESTY_HUMILITY: &str = "hexaco.honesty_humility";
    /// Generic “how stressed / in shadow mode” companion to [`super::PersonaAnchors::stress`].
    pub const STRESS_REACTIVITY: &str = "meta.stress_reactivity";
}

/// Built-in system_id values (hosts may invent more).
pub mod system {
    /// No generator attached.
    pub const NONE: &str = "none";
    /// Host-private tables / hand-authored.
    pub const HOST: &str = "host";
    /// Psychocosmic Dodecadic System (external crate/host — not imported by kit).
    pub const PDS: &str = "pds";
    /// Industry-style freeform trait bag only.
    pub const GENERIC: &str = "generic";
}

/// Generic personality attachment point (SoR for “how they feel/act under ease vs stress”
/// when a generator fills it; kit Core never interprets payload).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PersonaAnchors {
    /// Which generator filled this blob (`none`, `pds`, `host`, …).
    #[serde(default = "default_system_none")]
    pub system_id: String,
    /// Generator content/schema version (host-defined string).
    #[serde(default)]
    pub system_version: Option<String>,
    /// Freeform trait tags (`brave`, `witty`, `sector:openness`, …).
    #[serde(default)]
    pub trait_tags: Vec<String>,
    /// Named axes in \[0, 1\] (or host scale; document in system_version).
    /// Prefer prefixed names (`hexaco.openness`) for interop.
    #[serde(default)]
    pub axes: BTreeMap<String, f64>,
    /// 0.0 ≈ things going well (light expression); 1.0 ≈ under strain (shadow expression).
    /// Generators define how axes/tags *read* at a given stress — kit only stores the dial.
    #[serde(default)]
    pub stress: f64,
    /// Opaque system-specific JSON (PDS sectors, tables, seeds, …). Kit never parses.
    #[serde(default)]
    pub payload: Value,
}

fn default_system_none() -> String {
    system::NONE.into()
}

impl Default for PersonaAnchors {
    fn default() -> Self {
        Self {
            system_id: system::NONE.into(),
            system_version: None,
            trait_tags: Vec::new(),
            axes: BTreeMap::new(),
            stress: 0.0,
            payload: Value::Null,
        }
    }
}

impl PersonaAnchors {
    /// Empty / unused persona layer.
    pub fn none() -> Self {
        Self::default()
    }

    /// Host-authored or generic bag without a named external system.
    pub fn generic() -> Self {
        Self {
            system_id: system::GENERIC.into(),
            ..Self::default()
        }
    }

    /// Whether any generator has claimed this blob.
    pub fn is_active(&self) -> bool {
        self.system_id != system::NONE
            && (!self.trait_tags.is_empty()
                || !self.axes.is_empty()
                || self.payload != Value::Null)
    }

    /// Clamp stress into \[0, 1\].
    pub fn clamp_stress(&mut self) {
        if self.stress.is_finite() {
            self.stress = self.stress.clamp(0.0, 1.0);
        } else {
            self.stress = 0.0;
        }
    }

    /// Set a named axis (host/generator).
    pub fn set_axis(&mut self, name: impl Into<String>, value: f64) {
        let v = if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.axes.insert(name.into(), v);
    }
}

/// How to mint the kit identity for an NPC.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NpcMintKind {
    /// Unemployed arrival-style profile.
    Arrival,
    /// Occupational background mint.
    Background {
        /// Occupation id from content pack.
        occupation_id: String,
    },
}

impl Default for NpcMintKind {
    fn default() -> Self {
        Self::Arrival
    }
}

/// Host request describing who/where/why to spawn (inputs only — no generator).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NpcSpawnRequest {
    /// Content era lens for mint.
    pub era_id: String,
    /// Deterministic seed for mint/spawn/persona.
    pub seed: u64,
    /// Kit mint path.
    #[serde(default)]
    pub mint: NpcMintKind,
    /// Place / community for residency (optional).
    #[serde(default)]
    pub place_id: Option<String>,
    /// If place set: start as resident (else traveler when place set).
    #[serde(default)]
    pub as_resident: bool,
    /// Body template id when spawning body (default humanoid_default).
    #[serde(default = "default_template")]
    pub body_template_id: String,
    /// Skip body spawn (identity-only NPC).
    #[serde(default)]
    pub skip_body: bool,
    /// Skip persona generation (anchors stay `none`).
    #[serde(default)]
    pub skip_persona: bool,
    /// Freeform role label for host AI (`guard`, `merchant`, …).
    #[serde(default)]
    pub role: Option<String>,
    /// Host notes / quest slot ids.
    #[serde(default)]
    pub host_tags: Vec<String>,
}

fn default_template() -> String {
    "humanoid_default".into()
}

/// Planned steps a host (or glue) will run — documentary + checklist.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NpcSpawnPlan {
    /// Ordered step labels for hosts to implement.
    pub steps: Vec<String>,
}

impl NpcSpawnPlan {
    /// Canonical sequence (see persona-anchors-v1.md).
    pub fn standard(req: &NpcSpawnRequest) -> Self {
        let mut steps = vec![
            "1.resolve_role_and_place".into(),
            "2.optional_persona_generate".into(),
            "3.kit_mint_profile".into(),
            "4.optional_persona_bias_tags".into(),
            "5.optional_kit_spawn_body".into(),
            "6.optional_residency".into(),
            "7.optional_bag_loadout".into(),
            "8.compose_host_npc".into(),
            "9.host_ai_presentation".into(),
        ];
        if req.skip_persona {
            steps.retain(|s: &String| s.as_str() != "2.optional_persona_generate");
            steps.retain(|s: &String| s.as_str() != "4.optional_persona_bias_tags");
        }
        if req.skip_body {
            steps.retain(|s: &String| s.as_str() != "5.optional_kit_spawn_body");
        }
        if req.place_id.is_none() {
            steps.retain(|s: &String| s.as_str() != "6.optional_residency");
        }
        Self { steps }
    }
}

/// Kit-facing half of an NPC after spawn (host adds AI/mesh/dialogue).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HostNpc {
    /// Display label.
    pub label: String,
    /// Optional host role.
    #[serde(default)]
    pub role: Option<String>,
    /// Kit identity (competence, residency, career).
    pub profile: Profile,
    /// Optional continuous body.
    #[serde(default)]
    pub body: Option<BodyState>,
    /// Host-advisory action kinds from spawn.
    #[serde(default)]
    pub allowed_actions: Option<ActionAllowList>,
    /// Generic persona anchors (any generator).
    #[serde(default)]
    pub persona: PersonaAnchors,
    /// Optional goods.
    #[serde(default)]
    pub bag: InventoryBag,
    /// Host-only freeform tags (quest, faction mesh key, …).
    #[serde(default)]
    pub host_tags: Vec<String>,
}

impl HostNpc {
    /// Subject id for social/conflict books.
    pub fn subject_id(&self) -> String {
        crate::social::subject_id_from_profile(&self.profile)
    }
}

/// Document-only helper: describe the bridge without calling a generator.
///
/// Real hosts implement steps 2/4 with PDS or other systems; kit only stores
/// the resulting [`PersonaAnchors`].
pub fn plan_npc_spawn(req: &NpcSpawnRequest) -> NpcSpawnPlan {
    NpcSpawnPlan::standard(req)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_persona_inactive() {
        let p = PersonaAnchors::none();
        assert!(!p.is_active());
        assert_eq!(p.system_id, system::NONE);
    }

    #[test]
    fn plan_skips_body_and_persona_when_requested() {
        let req = NpcSpawnRequest {
            era_id: "NEO".into(),
            seed: 1,
            mint: NpcMintKind::Arrival,
            place_id: None,
            as_resident: false,
            body_template_id: "humanoid_default".into(),
            skip_body: true,
            skip_persona: true,
            role: Some("guard".into()),
            host_tags: vec![],
        };
        let plan = plan_npc_spawn(&req);
        assert!(plan.steps.iter().all(|s| !s.contains("persona")));
        assert!(plan.steps.iter().all(|s| !s.contains("spawn_body")));
    }

    #[test]
    fn axis_clamp() {
        let mut p = PersonaAnchors::generic();
        p.set_axis(axis::OPENNESS, 1.5);
        assert!((p.axes[axis::OPENNESS] - 1.0).abs() < 1e-9);
        for name in [
            axis::CONSCIENTIOUSNESS,
            axis::EXTRAVERSION,
            axis::AGREEABLENESS,
            axis::EMOTIONALITY,
            axis::HONESTY_HUMILITY,
            axis::STRESS_REACTIVITY,
        ] {
            p.set_axis(name, 0.5);
        }
        assert_eq!(system::HOST, "host");
        assert_eq!(system::PDS, "pds");
        p.stress = 2.0;
        p.clamp_stress();
        assert!((p.stress - 1.0).abs() < 1e-9);
    }
}

//! Host-side XR **feel** bindings for kit item class ids.
//!
//! Portable identity uses `bronze_spear`; the host binds mass, reach, and
//! swing curves for continuous VR/AR tracking.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Errors loading feel packs.
#[derive(Debug, thiserror::Error)]
pub enum FeelError {
    /// IO failure.
    #[error("io {path}: {source}")]
    Io {
        /// Path that failed.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// JSON parse failure.
    #[error("parse {path}: {message}")]
    Parse {
        /// Path that failed.
        path: PathBuf,
        /// Message.
        message: String,
    },
    /// Duplicate class binding.
    #[error("duplicate feel binding for `{0}`")]
    Duplicate(String),
}

/// How the weapon is held in XR (drives two-controller vs one-hand IK).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Grip {
    /// Primary hand only.
    OneHand,
    /// Two-hand staff / spear.
    TwoHand,
    /// Off-hand only (rare for weapons).
    Offhand,
}

/// Contact surface that scored the hit (host collider tags).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ContactKind {
    /// Cutting edge.
    Edge,
    /// Tip / thrust.
    Point,
    /// Blunt face / pommel / staff.
    Face,
}

/// XR combat binding for one kit **weapon** (or improvised tool) class id.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WeaponFeel {
    /// Kit item class id (`stone_knife`, `bronze_spear`, …).
    pub item_class_id: String,
    /// Display label for host debug HUD.
    #[serde(default)]
    pub name: String,
    /// Grip mode for XR IK.
    pub grip: Grip,
    /// Approximate mass (kg) — host may use for haptics / inertia.
    pub mass_kg: f64,
    /// Approximate length (m) — reach / tip sampling.
    pub length_m: f64,
    /// Default damage surface when host does not classify finer colliders.
    pub primary_contact: ContactKind,
    /// Damage at [`Self::ref_speed_mps`] impact speed (unmodified).
    pub damage_at_ref_speed: f64,
    /// Reference swing/thrust speed (m/s) for scaling.
    pub ref_speed_mps: f64,
    /// Base attacker stamina spent when a swing connects or is blocked.
    pub stamina_per_swing: f64,
    /// Below this impact speed the strike is a tap (no damage).
    #[serde(default = "default_min_impact")]
    pub min_impact_speed_mps: f64,
    /// Soft recommendation only — never gates swinging.
    #[serde(default)]
    pub recommended_skill_id: Option<String>,
    /// Freeform host notes.
    #[serde(default)]
    pub notes: String,
}

fn default_min_impact() -> f64 {
    1.0
}

/// Armor / shield XR binding.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArmorSlot {
    /// Head.
    Head,
    /// Torso.
    Body,
    /// Offhand shield.
    Offhand,
    /// Other.
    Other,
}

/// XR combat binding for one kit **armor/shield** class id.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ArmorFeel {
    /// Kit item class id.
    pub item_class_id: String,
    /// Display label.
    #[serde(default)]
    pub name: String,
    /// Equipment slot for host attach.
    pub slot: ArmorSlot,
    /// True if this can actively block (shield collider).
    #[serde(default)]
    pub is_shield: bool,
    /// Passive damage reduction 0..1 when this piece is hit.
    #[serde(default)]
    pub mitigation: f64,
    /// Active block absorption 0..1 when `defender_blocking` (shields).
    #[serde(default)]
    pub block_absorb: f64,
    /// Defender stamina when actively blocking a hit.
    #[serde(default)]
    pub stamina_on_block: f64,
    /// Defender stamina when hit while wearing (shock).
    #[serde(default)]
    pub stamina_on_hit: f64,
    /// Freeform notes.
    #[serde(default)]
    pub notes: String,
}

/// Loaded weapon feel catalog.
#[derive(Debug, Clone, Default)]
pub struct WeaponFeelPack {
    by_id: BTreeMap<String, WeaponFeel>,
}

impl WeaponFeelPack {
    /// Load a JSON array file.
    pub fn load_file(path: impl AsRef<Path>) -> Result<Self, FeelError> {
        let path = path.as_ref();
        let text = fs::read_to_string(path).map_err(|source| FeelError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let rows: Vec<WeaponFeel> = serde_json::from_str(&text).map_err(|e| FeelError::Parse {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
        let mut by_id = BTreeMap::new();
        for row in rows {
            let id = row.item_class_id.clone();
            if by_id.insert(id.clone(), row).is_some() {
                return Err(FeelError::Duplicate(id));
            }
        }
        Ok(Self { by_id })
    }

    /// Lookup by kit class id.
    pub fn get(&self, item_class_id: &str) -> Option<&WeaponFeel> {
        self.by_id.get(item_class_id)
    }

    /// All bindings.
    pub fn iter(&self) -> impl Iterator<Item = &WeaponFeel> {
        self.by_id.values()
    }

    /// Count.
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// Empty?
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

/// Loaded armor feel catalog.
#[derive(Debug, Clone, Default)]
pub struct ArmorFeelPack {
    by_id: BTreeMap<String, ArmorFeel>,
}

impl ArmorFeelPack {
    /// Load a JSON array file.
    pub fn load_file(path: impl AsRef<Path>) -> Result<Self, FeelError> {
        let path = path.as_ref();
        let text = fs::read_to_string(path).map_err(|source| FeelError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let rows: Vec<ArmorFeel> = serde_json::from_str(&text).map_err(|e| FeelError::Parse {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
        let mut by_id = BTreeMap::new();
        for row in rows {
            let id = row.item_class_id.clone();
            if by_id.insert(id.clone(), row).is_some() {
                return Err(FeelError::Duplicate(id));
            }
        }
        Ok(Self { by_id })
    }

    /// Lookup.
    pub fn get(&self, item_class_id: &str) -> Option<&ArmorFeel> {
        self.by_id.get(item_class_id)
    }

    /// All.
    pub fn iter(&self) -> impl Iterator<Item = &ArmorFeel> {
        self.by_id.values()
    }

    /// Count.
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// Empty?
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::example_data_dir;

    #[test]
    fn loads_example_weapons() {
        let p = WeaponFeelPack::load_file(example_data_dir().join("weapon_feel.json")).unwrap();
        assert!(p.get("bronze_spear").is_some());
        assert!(p.get("stone_knife").is_some());
        assert!(p.len() >= 5);
    }
}

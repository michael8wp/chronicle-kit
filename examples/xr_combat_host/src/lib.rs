//! Example **VR/AR host** combat layer over chronicle-kit.
//!
//! ## Platform choice (pinned here)
//!
//! | Target | Role |
//! |--------|------|
//! | **Primary** | Continuous **VR/AR** melee — controller/hand velocity + colliders |
//! | **Secondary** | Flat mouse/keyboard — see `examples/desktop_combat_host` |
//! | **Out of scope** | Turn-based / multipass offer–counter rounds as the main loop |
//!
//! chronicle-kit stays presentation-free: item **class ids**, skills, body
//! channels, animal threat. This crate shows how a host maps those to
//! **feel** (mass, reach, swing damage) and **continuous strikes**.
//!
//! Engagement is **never skill-gated** (same rule as animals): unskilled
//! players may swing a spear at a bear; skill only soft-modulates damage
//! and stamina cost.
//!
//! ```text
//! XR tracking → ContactReport → resolve_strike → Action[] → BodyState::apply
//! ```

#![deny(missing_docs)]

mod feel;
mod strike;

pub use feel::{
    ArmorFeel, ArmorFeelPack, ArmorSlot, ContactKind, Grip, WeaponFeel, WeaponFeelPack,
};
pub use strike::{
    combat_skill_mods, resolve_strike, ActorCombatMods, ContactReport, StrikeResult,
};

use std::path::{Path, PathBuf};

/// Example pack directory (`examples/xr_combat_host/data`).
pub fn example_data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data")
}

/// Load both feel packs from a directory containing `weapon_feel.json` and
/// `armor_feel.json` (arrays).
pub fn load_feel_packs(
    dir: impl AsRef<Path>,
) -> Result<(WeaponFeelPack, ArmorFeelPack), feel::FeelError> {
    let dir = dir.as_ref();
    let weapons = WeaponFeelPack::load_file(dir.join("weapon_feel.json"))?;
    let armor = ArmorFeelPack::load_file(dir.join("armor_feel.json"))?;
    Ok((weapons, armor))
}

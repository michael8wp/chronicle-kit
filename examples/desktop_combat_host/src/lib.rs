//! Example **mouse/keyboard** host combat layer over chronicle-kit.
//!
//! Reuses the same continuous combat pipeline as [`xr_combat_host`]:
//!
//! ```text
//! MKB events → DesktopAttackIntent → ContactReport → resolve_strike → Action[]
//! ```
//!
//! Feel packs and strike math live in `xr_combat_host` (shared host combat core).
//! This crate only maps **flat input** (buttons, mouse delta, hold charge) into
//! the same [`xr_combat_host::ContactReport`] shape an XR host would fill from
//! controller velocity.
//!
//! Not turn-based: hosts can emit intents every animation contact or mouse release.

#![deny(missing_docs)]

mod input;
mod map;

pub use input::{
    DesktopAttackKind, DesktopAttackIntent, DesktopCombatConfig, DesktopCombatState,
    DesktopInputEvent, DesktopKey, MouseButton, DEFAULT_WEAPON_HOTKEYS,
};
pub use map::{impact_speed_from_desktop, map_desktop_attack, DesktopTargetContext};

/// Re-export shared combat surface so desktop hosts need one import path.
pub use xr_combat_host::{
    combat_skill_mods, example_data_dir, load_feel_packs, resolve_strike, ActorCombatMods,
    ArmorFeel, ArmorFeelPack, ContactKind, ContactReport, Grip, StrikeResult, WeaponFeel,
    WeaponFeelPack,
};

//! Integrated **example host** for chronicle-kit development.
//!
//! Loads the full content surface and drives it through **desktop combat
//! controls** (and the same strike path as XR). Not a ship product — a
//! sandbox to exercise identity, body, ecosystem, economy, and combat together.
//!
//! ```text
//! kit packs + HostWorld
//!   ← commands / MKB combat state
//!   → Profile, BodyState, stocks, ecosystem densities, strikes
//! ```
//!
//! Run: `cargo run -p kit_sandbox`

#![deny(missing_docs)]

mod commands;
mod world;

pub use commands::{dispatch, CommandResult};
pub use world::{Actor, HostWorld, WorldError};

/// Re-export control surface used by the sandbox.
pub use desktop_combat_host::{
    DesktopAttackKind, DesktopCombatState, DesktopInputEvent, DesktopKey, MouseButton,
    DEFAULT_WEAPON_HOTKEYS,
};

//! Runtime multi-channel body balances (health, stamina, hunger, thirst, fatigue).
//!
//! Continuous timeline: pure numeric [`Action`] apply (instant + effect lifecycle)
//! and [`BodyState::tick`] (base rates + ongoing effects). No battle/out-of-battle
//! mode split. No content IDs, no physics branding. See workspace `CLAIMS.md`.

#![deny(missing_docs)]

mod actions;
mod body;
mod error;

pub use actions::{Action, OngoingEffect};
pub use body::{BodyState, ChannelLimits, Channels, PassiveRates};
pub use error::VitalError;

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

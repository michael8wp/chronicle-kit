//! Runtime multi-channel body balances (health, stamina, hunger, thirst, fatigue).
//!
//! Pure numeric [`Action`] apply + passive [`BodyState::tick`]. No content IDs,
//! no physics branding. See workspace `CLAIMS.md`.

#![deny(missing_docs)]

mod actions;
mod body;
mod error;

pub use actions::Action;
pub use body::{BodyState, ChannelLimits, Channels, PassiveRates};
pub use error::VitalError;

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

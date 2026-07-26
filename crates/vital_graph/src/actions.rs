//! Pure numeric actions (Model A — no content ids).

use serde::{Deserialize, Serialize};

/// Instantaneous channel mutations (no passive rates).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Action {
    /// Reduce hunger/thirst and optionally gain stamina.
    Eat {
        /// Subtracted from hunger (floor 0).
        hunger_relief: f64,
        /// Subtracted from thirst (floor 0).
        thirst_relief: f64,
        /// Added to stamina (then clamped).
        stamina_gain: f64,
    },
    /// Subtract from health.
    TakeDamage {
        /// Must be `>= 0`.
        amount: f64,
    },
    /// Reduce fatigue and gain stamina.
    Rest {
        /// Subtracted from fatigue (floor 0).
        fatigue_relief: f64,
        /// Added to stamina.
        stamina_gain: f64,
    },
}

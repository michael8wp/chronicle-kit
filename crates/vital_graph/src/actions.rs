//! Pure numeric actions (Model A — no content ids).
//!
//! Instant and ongoing effects share one pipeline: hosts `apply` then `tick`
//! with no separate battle mode.

use serde::{Deserialize, Serialize};

/// Ongoing channel influence applied every tick until duration ends or cancel.
///
/// Same rules whether the host thinks the character is “in combat” or not.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OngoingEffect {
    /// Host-stable id for cancel / replace (e.g. `bleed`, `warmth`).
    pub id: String,
    /// Ticks remaining; `None` means until [`Action::CancelEffect`].
    pub remaining_ticks: Option<u64>,
    /// Added to health each tick (negative = damage over time).
    #[serde(default)]
    pub health_per_tick: f64,
    /// Added to stamina each tick.
    #[serde(default)]
    pub stamina_per_tick: f64,
    /// Added to hunger each tick.
    #[serde(default)]
    pub hunger_per_tick: f64,
    /// Added to thirst each tick.
    #[serde(default)]
    pub thirst_per_tick: f64,
    /// Added to fatigue each tick.
    #[serde(default)]
    pub fatigue_per_tick: f64,
}

impl OngoingEffect {
    /// Finite-duration effect with only health-over-time set (convenience).
    pub fn health_over_time(id: impl Into<String>, ticks: u64, health_per_tick: f64) -> Self {
        Self {
            id: id.into(),
            remaining_ticks: Some(ticks),
            health_per_tick,
            stamina_per_tick: 0.0,
            hunger_per_tick: 0.0,
            thirst_per_tick: 0.0,
            fatigue_per_tick: 0.0,
        }
    }
}

/// Instantaneous mutations and effect lifecycle (no passive base rates).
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
    /// Add to health (heal / recover).
    Heal {
        /// Must be `>= 0`.
        amount: f64,
    },
    /// Subtract from stamina (exertion).
    SpendStamina {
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
    /// Attach or replace an ongoing effect with the same `id`.
    StartEffect {
        /// Effect to run on subsequent ticks (and already-attached list).
        effect: OngoingEffect,
    },
    /// Remove all ongoing effects with this id.
    CancelEffect {
        /// Effect id.
        id: String,
    },
}

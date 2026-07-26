//! Thin join between identity mint and body runtime.
//!
//! `spawn(Profile) → BodyState + ActionAllowList`; food id → pure numeric actions.
//! See workspace design: mint → spawn → apply → tick.

#![deny(missing_docs)]

/// Crate version (workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Placeholder until PR7–PR8.
pub fn scaffold_ok() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_compiles() {
        assert!(scaffold_ok());
        // era_skills content loads for integration smoke
        let dir = era_skills::workspace_data_dir();
        let pack = era_skills::ContentPack::load_dir(&dir).expect("content pack");
        assert_eq!(pack.skill_count(), 9);
        // vital_graph smoke
        use vital_graph::{Action, BodyState, ChannelLimits, Channels, PassiveRates};
        let mut body = BodyState::new(
            Channels {
                health: 100.0,
                stamina: 50.0,
                hunger: 30.0,
                thirst: 20.0,
                fatigue: 5.0,
            },
            ChannelLimits {
                max_health: 100.0,
                max_stamina: 100.0,
                max_hunger: 100.0,
                max_thirst: 100.0,
                max_fatigue: 100.0,
            },
            PassiveRates {
                hunger_per_tick: 1.0,
                thirst_per_tick: 0.5,
                fatigue_per_tick: 0.25,
                stamina_regen_per_tick: 1.0,
                starvation_health_damage: 0.5,
                hunger_damage_threshold: 90.0,
            },
            true,
            0,
        );
        body.apply(&Action::TakeDamage { amount: 1.0 }).unwrap();
        assert!((body.channels.health - 99.0).abs() < 1e-9);
    }
}

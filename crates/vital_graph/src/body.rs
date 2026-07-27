//! Body state: channels, limits, rates, ongoing effects, apply + tick.

use crate::actions::{Action, OngoingEffect};
use crate::error::VitalError;
use serde::{Deserialize, Serialize};

/// Instant channel balances.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Channels {
    /// Hit points (0 = dead when applied after clamp).
    pub health: f64,
    /// Exertion reserve.
    pub stamina: f64,
    /// Higher = hungrier.
    pub hunger: f64,
    /// Higher = thirstier.
    pub thirst: f64,
    /// Higher = more tired.
    pub fatigue: f64,
}

/// Upper bounds for each channel.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChannelLimits {
    /// Max health.
    pub max_health: f64,
    /// Max stamina.
    pub max_stamina: f64,
    /// Max hunger.
    pub max_hunger: f64,
    /// Max thirst.
    pub max_thirst: f64,
    /// Max fatigue.
    pub max_fatigue: f64,
}

/// Passive rates applied each tick (base metabolism; separate from [`OngoingEffect`]).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PassiveRates {
    /// Hunger increase per tick.
    pub hunger_per_tick: f64,
    /// Thirst increase per tick.
    pub thirst_per_tick: f64,
    /// Fatigue increase per tick.
    pub fatigue_per_tick: f64,
    /// Stamina regen per tick.
    pub stamina_regen_per_tick: f64,
    /// Health loss when hunger is at/above threshold.
    pub starvation_health_damage: f64,
    /// Hunger level that triggers starvation damage.
    pub hunger_damage_threshold: f64,
}

/// Runtime body: channels + limits + rates + ongoing effects + life flags.
///
/// Continuous timeline: the same `apply` / `tick` path is used whether the host
/// frames the moment as combat, travel, or rest.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BodyState {
    /// Current balances.
    pub channels: Channels,
    /// Caps.
    pub limits: ChannelLimits,
    /// Passive rates.
    pub rates: PassiveRates,
    /// Active ongoing effects (order is apply order; deterministic host lists preferred).
    #[serde(default)]
    pub effects: Vec<OngoingEffect>,
    /// False when health has reached 0.
    pub alive: bool,
    /// Number of completed passive ticks.
    pub tick: u64,
}

impl BodyState {
    /// Construct a fully specified body (typically from join/spawn).
    pub fn new(
        channels: Channels,
        limits: ChannelLimits,
        rates: PassiveRates,
        alive: bool,
        tick: u64,
    ) -> Self {
        Self::with_effects(channels, limits, rates, Vec::new(), alive, tick)
    }

    /// Construct with an initial effect list.
    pub fn with_effects(
        channels: Channels,
        limits: ChannelLimits,
        rates: PassiveRates,
        effects: Vec<OngoingEffect>,
        alive: bool,
        tick: u64,
    ) -> Self {
        let mut body = Self {
            channels,
            limits,
            rates,
            effects,
            alive,
            tick,
        };
        body.clamp_all();
        if body.channels.health <= 0.0 {
            body.channels.health = 0.0;
            body.alive = false;
        }
        body
    }

    /// Instantaneous mutation or effect lifecycle, then clamp, then death check.
    ///
    /// Does **not** run passive rates or per-tick effect deltas (those are [`Self::tick`]).
    pub fn apply(&mut self, action: &Action) -> Result<(), VitalError> {
        if !self.alive {
            return Err(VitalError::Dead);
        }

        match action {
            Action::Eat {
                hunger_relief,
                thirst_relief,
                stamina_gain,
            } => {
                self.channels.hunger = (self.channels.hunger - hunger_relief).max(0.0);
                self.channels.thirst = (self.channels.thirst - thirst_relief).max(0.0);
                self.channels.stamina += stamina_gain;
            }
            Action::TakeDamage { amount } => {
                if *amount < 0.0 {
                    return Err(VitalError::InvalidAction(
                        "TakeDamage amount must be >= 0".into(),
                    ));
                }
                self.channels.health -= amount;
            }
            Action::Heal { amount } => {
                if *amount < 0.0 {
                    return Err(VitalError::InvalidAction("Heal amount must be >= 0".into()));
                }
                self.channels.health += amount;
            }
            Action::SpendStamina { amount } => {
                if *amount < 0.0 {
                    return Err(VitalError::InvalidAction(
                        "SpendStamina amount must be >= 0".into(),
                    ));
                }
                self.channels.stamina = (self.channels.stamina - amount).max(0.0);
            }
            Action::Rest {
                fatigue_relief,
                stamina_gain,
            } => {
                self.channels.fatigue = (self.channels.fatigue - fatigue_relief).max(0.0);
                self.channels.stamina += stamina_gain;
            }
            Action::StartEffect { effect } => {
                // Replace same id so re-application is deterministic and simple.
                self.effects.retain(|e| e.id != effect.id);
                self.effects.push(effect.clone());
            }
            Action::CancelEffect { id } => {
                self.effects.retain(|e| e.id != *id);
            }
        }

        self.clamp_all();
        self.apply_death_check();
        Ok(())
    }

    /// Run base passive rates + ongoing effects `n` times (no instant actions).
    ///
    /// Per tick:
    /// 1. base metabolism rates (+ starvation rule)
    /// 2. each ongoing effect’s per-tick deltas (list order)
    /// 3. clamp + death check
    /// 4. decrement finite durations; drop expired
    /// 5. `tick += 1`
    ///
    /// Stops early if death occurs; `tick` reflects completed steps.
    pub fn tick(&mut self, n: u64) -> Result<(), VitalError> {
        if !self.alive {
            return Err(VitalError::Dead);
        }

        for _ in 0..n {
            // 1. base rates
            self.channels.hunger += self.rates.hunger_per_tick;
            self.channels.thirst += self.rates.thirst_per_tick;
            self.channels.fatigue += self.rates.fatigue_per_tick;
            self.channels.stamina += self.rates.stamina_regen_per_tick;

            if self.channels.hunger >= self.rates.hunger_damage_threshold {
                self.channels.health -= self.rates.starvation_health_damage;
            }

            // 2. ongoing effects
            for effect in &self.effects {
                self.channels.health += effect.health_per_tick;
                self.channels.stamina += effect.stamina_per_tick;
                self.channels.hunger += effect.hunger_per_tick;
                self.channels.thirst += effect.thirst_per_tick;
                self.channels.fatigue += effect.fatigue_per_tick;
            }

            self.clamp_all();
            self.tick = self.tick.saturating_add(1);
            self.apply_death_check();

            // 3. duration bookkeeping (even if dead — list stays consistent)
            let mut kept = Vec::with_capacity(self.effects.len());
            for mut effect in self.effects.drain(..) {
                if let Some(rem) = effect.remaining_ticks.as_mut() {
                    if *rem > 0 {
                        *rem -= 1;
                    }
                    if *rem == 0 {
                        continue; // expired
                    }
                }
                kept.push(effect);
            }
            self.effects = kept;

            if !self.alive {
                return Ok(());
            }
        }
        Ok(())
    }

    /// Whether an effect id is currently attached.
    pub fn has_effect(&self, id: &str) -> bool {
        self.effects.iter().any(|e| e.id == id)
    }

    /// Clamp each channel into `[0, max_*]`.
    pub fn clamp_all(&mut self) {
        self.channels.health = self.channels.health.clamp(0.0, self.limits.max_health);
        self.channels.stamina = self.channels.stamina.clamp(0.0, self.limits.max_stamina);
        self.channels.hunger = self.channels.hunger.clamp(0.0, self.limits.max_hunger);
        self.channels.thirst = self.channels.thirst.clamp(0.0, self.limits.max_thirst);
        self.channels.fatigue = self.channels.fatigue.clamp(0.0, self.limits.max_fatigue);
    }

    fn apply_death_check(&mut self) {
        if self.channels.health <= 0.0 {
            self.channels.health = 0.0;
            self.alive = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::Action;

    fn sample_body() -> BodyState {
        BodyState::new(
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
        )
    }

    #[test]
    fn eat_and_damage_stack_without_tick() {
        let mut b = sample_body();
        b.apply(&Action::Eat {
            hunger_relief: 10.0,
            thirst_relief: 5.0,
            stamina_gain: 10.0,
        })
        .unwrap();
        assert!((b.channels.hunger - 20.0).abs() < 1e-9);
        b.apply(&Action::TakeDamage { amount: 10.0 }).unwrap();
        assert!((b.channels.health - 90.0).abs() < 1e-9);
        assert_eq!(b.tick, 0);
    }

    #[test]
    fn tick_passive_rates() {
        let mut b = sample_body();
        b.tick(10).unwrap();
        assert_eq!(b.tick, 10);
        assert!((b.channels.hunger - 40.0).abs() < 1e-9);
        assert!((b.channels.health - 100.0).abs() < 1e-9);
    }

    #[test]
    fn starvation_damages_health() {
        let mut b = sample_body();
        b.channels.hunger = 90.0;
        b.tick(1).unwrap();
        assert!((b.channels.health - 99.5).abs() < 1e-9);
    }

    #[test]
    fn take_damage_can_kill() {
        let mut b = sample_body();
        b.apply(&Action::TakeDamage { amount: 150.0 }).unwrap();
        assert!(!b.alive);
        assert!(b.apply(&Action::TakeDamage { amount: 1.0 }).is_err());
    }

    #[test]
    fn tick_stops_early_on_death() {
        let mut b = sample_body();
        b.channels.health = 0.4;
        b.channels.hunger = 90.0;
        b.rates.starvation_health_damage = 0.5;
        b.tick(10).unwrap();
        assert!(!b.alive);
        assert_eq!(b.tick, 1);
    }

    #[test]
    fn negative_damage_rejected() {
        let mut b = sample_body();
        let err = b.apply(&Action::TakeDamage { amount: -1.0 }).unwrap_err();
        assert!(matches!(err, VitalError::InvalidAction(_)));
    }

    #[test]
    fn golden_order_eat_damage_tick() {
        let mut b = sample_body();
        b.apply(&Action::Eat {
            hunger_relief: 20.0,
            thirst_relief: 0.0,
            stamina_gain: 5.0,
        })
        .unwrap();
        b.apply(&Action::TakeDamage { amount: 10.0 }).unwrap();
        b.tick(10).unwrap();
        assert_eq!(b.tick, 10);
        assert!((b.channels.health - 90.0).abs() < 1e-9);
        assert!((b.channels.hunger - 20.0).abs() < 1e-9);
    }

    #[test]
    fn rest_reduces_fatigue() {
        let mut b = sample_body();
        b.apply(&Action::Rest {
            fatigue_relief: 3.0,
            stamina_gain: 5.0,
        })
        .unwrap();
        assert!((b.channels.fatigue - 2.0).abs() < 1e-9);
    }

    #[test]
    fn bleed_over_time_same_path_as_any_tick() {
        let mut b = sample_body();
        b.apply(&Action::StartEffect {
            effect: OngoingEffect::health_over_time("bleed", 5, -2.0),
        })
        .unwrap();
        assert!(b.has_effect("bleed"));
        b.tick(5).unwrap();
        // 100 - 2*5 = 90
        assert!((b.channels.health - 90.0).abs() < 1e-9);
        assert!(!b.has_effect("bleed"));
        assert_eq!(b.tick, 5);
    }

    #[test]
    fn cancel_effect_stops_dot() {
        let mut b = sample_body();
        b.apply(&Action::StartEffect {
            effect: OngoingEffect::health_over_time("bleed", 100, -10.0),
        })
        .unwrap();
        b.tick(1).unwrap();
        assert!((b.channels.health - 90.0).abs() < 1e-9);
        b.apply(&Action::CancelEffect {
            id: "bleed".into(),
        })
        .unwrap();
        b.tick(5).unwrap();
        assert!((b.channels.health - 90.0).abs() < 1e-9);
    }

    #[test]
    fn heal_and_spend_stamina() {
        let mut b = sample_body();
        b.apply(&Action::TakeDamage { amount: 20.0 }).unwrap();
        b.apply(&Action::Heal { amount: 5.0 }).unwrap();
        assert!((b.channels.health - 85.0).abs() < 1e-9);
        b.apply(&Action::SpendStamina { amount: 10.0 }).unwrap();
        assert!((b.channels.stamina - 40.0).abs() < 1e-9);
    }

    #[test]
    fn start_effect_replaces_same_id() {
        let mut b = sample_body();
        b.apply(&Action::StartEffect {
            effect: OngoingEffect::health_over_time("x", 10, -1.0),
        })
        .unwrap();
        b.apply(&Action::StartEffect {
            effect: OngoingEffect::health_over_time("x", 2, -5.0),
        })
        .unwrap();
        assert_eq!(b.effects.len(), 1);
        b.tick(2).unwrap();
        assert!((b.channels.health - 90.0).abs() < 1e-9); // -5 * 2
        assert!(!b.has_effect("x"));
    }
}

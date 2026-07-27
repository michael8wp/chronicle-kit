//! Mouse/keyboard event model for continuous desktop combat.
//!
//! A real host would feed these from `winit` / engine input. This module is
//! pure and windowless so demos and tests stay deterministic.

use serde::{Deserialize, Serialize};

/// Default number keys → example kit weapon class ids (hotbar).
pub const DEFAULT_WEAPON_HOTKEYS: &[(&str, &str)] = &[
    ("1", "stone_knife"),
    ("2", "bone_point"),
    ("3", "bronze_spear"),
    ("4", "bronze_axe"),
    ("5", "herding_staff"),
];

/// Mouse buttons the combat mapper understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseButton {
    /// Primary — light / charged swing.
    Left,
    /// Secondary — block (hold) or heavy chord with modifiers.
    Right,
    /// Tertiary — thrust / poke.
    Middle,
}

/// Keys relevant to combat (movement keys are host locomotion, not listed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DesktopKey {
    /// Block (alternate to RMB).
    Block,
    /// Force thrust style when attacking.
    ThrustMod,
    /// Weapon hotbar slot 1.
    Hotbar1,
    /// Weapon hotbar slot 2.
    Hotbar2,
    /// Weapon hotbar slot 3.
    Hotbar3,
    /// Weapon hotbar slot 4.
    Hotbar4,
    /// Weapon hotbar slot 5.
    Hotbar5,
}

/// One OS-level input sample (or a scripted test event).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DesktopInputEvent {
    /// Mouse delta this frame (pixels); host converts to px/s with dt.
    MouseMove {
        /// Horizontal pixels.
        dx: f64,
        /// Vertical pixels.
        dy: f64,
        /// Frame dt seconds (must be > 0).
        dt: f64,
    },
    /// Button down/up.
    MouseButton {
        /// Which button.
        button: MouseButton,
        /// Pressed = true, released = false.
        pressed: bool,
    },
    /// Combat key down/up.
    Key {
        /// Which key.
        key: DesktopKey,
        /// Pressed = true, released = false.
        pressed: bool,
    },
}

/// Attack style inferred from MKB chords (still continuous, not a combat “turn”).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DesktopAttackKind {
    /// Quick LMB click / short hold.
    Light,
    /// Long LMB hold then release (charge).
    Heavy,
    /// MMB or LMB+thrust mod — favors point contact.
    Thrust,
}

/// Intent emitted when a desktop attack **connects** (animation event or release+ray hit).
#[derive(Debug, Clone, PartialEq)]
pub struct DesktopAttackIntent {
    /// Kit weapon class id currently equipped.
    pub weapon_class_id: String,
    /// Light / heavy / thrust.
    pub kind: DesktopAttackKind,
    /// Smoothed mouse speed (px/s) during the swing window.
    pub mouse_speed_px_s: f64,
    /// How long the primary button was held before release (seconds).
    pub hold_duration_s: f64,
    /// Host raycast / hurtbox confirmed a hit this frame.
    pub hit_confirmed: bool,
}

/// Tunables for mapping MKB → synthetic impact speed.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DesktopCombatConfig {
    /// Hold longer than this (s) promotes light → heavy on LMB release.
    pub heavy_hold_s: f64,
    /// px/s that roughly maps to +1 m/s impact (before caps).
    pub mouse_px_per_mps: f64,
    /// Max mouse contribution to impact speed (m/s).
    pub max_mouse_bonus_mps: f64,
    /// Light attack base speed (m/s).
    pub light_base_mps: f64,
    /// Heavy attack base speed (m/s).
    pub heavy_base_mps: f64,
    /// Thrust attack base speed (m/s).
    pub thrust_base_mps: f64,
    /// Extra m/s per second of charge beyond heavy threshold.
    pub charge_mps_per_s: f64,
    /// Mouse speed EMA blend (0..1 per sample; higher = snappier).
    pub mouse_ema: f64,
}

impl Default for DesktopCombatConfig {
    fn default() -> Self {
        Self {
            heavy_hold_s: 0.35,
            mouse_px_per_mps: 900.0,
            max_mouse_bonus_mps: 3.5,
            light_base_mps: 2.8,
            heavy_base_mps: 4.2,
            thrust_base_mps: 4.8,
            charge_mps_per_s: 1.5,
            mouse_ema: 0.35,
        }
    }
}

/// Tracks held buttons and mouse velocity for a desktop combat actor.
#[derive(Debug, Clone)]
pub struct DesktopCombatState {
    /// Equipped kit weapon class id.
    pub weapon_class_id: String,
    /// Config.
    pub config: DesktopCombatConfig,
    /// EMA of mouse speed (px/s).
    pub mouse_speed_px_s: f64,
    /// LMB held.
    pub primary_down: bool,
    /// Seconds primary has been held (while down).
    pub primary_hold_s: f64,
    /// Peak mouse speed while primary held (swing energy).
    pub swing_mouse_peak_px_s: f64,
    /// Block held (RMB or Block key).
    pub block_held: bool,
    /// Thrust modifier held.
    pub thrust_mod: bool,
    /// RMB down (block default).
    rmb_down: bool,
    /// Explicit block key.
    block_key: bool,
}

impl DesktopCombatState {
    /// New state with starting weapon.
    pub fn new(weapon_class_id: impl Into<String>) -> Self {
        Self {
            weapon_class_id: weapon_class_id.into(),
            config: DesktopCombatConfig::default(),
            mouse_speed_px_s: 0.0,
            primary_down: false,
            primary_hold_s: 0.0,
            swing_mouse_peak_px_s: 0.0,
            block_held: false,
            thrust_mod: false,
            rmb_down: false,
            block_key: false,
        }
    }

    /// Apply one input event. Returns an [`DesktopAttackIntent`] when an attack fires
    /// (primary **release** with optional host hit flag left to caller — use
    /// [`Self::attack_on_primary_release`]).
    pub fn apply_event(&mut self, event: &DesktopInputEvent) {
        match event {
            DesktopInputEvent::MouseMove { dx, dy, dt } => {
                let dt = if *dt > 1e-6 { *dt } else { 1.0 / 60.0 };
                let inst = (dx * dx + dy * dy).sqrt() / dt;
                let a = self.config.mouse_ema.clamp(0.05, 1.0);
                self.mouse_speed_px_s = a * inst + (1.0 - a) * self.mouse_speed_px_s;
                if self.primary_down {
                    self.swing_mouse_peak_px_s =
                        self.swing_mouse_peak_px_s.max(self.mouse_speed_px_s);
                }
            }
            DesktopInputEvent::MouseButton { button, pressed } => match button {
                MouseButton::Left => {
                    if *pressed {
                        self.primary_down = true;
                        self.primary_hold_s = 0.0;
                        self.swing_mouse_peak_px_s = self.mouse_speed_px_s;
                    } else {
                        self.primary_down = false;
                    }
                }
                MouseButton::Right => {
                    self.rmb_down = *pressed;
                    self.sync_block();
                }
                MouseButton::Middle => {
                    // Middle is handled as instant thrust intent by the host via
                    // `attack_thrust_now` — state only tracks if needed later.
                    let _ = pressed;
                }
            },
            DesktopInputEvent::Key { key, pressed } => match key {
                DesktopKey::Block => {
                    self.block_key = *pressed;
                    self.sync_block();
                }
                DesktopKey::ThrustMod => self.thrust_mod = *pressed,
                DesktopKey::Hotbar1 => {
                    if *pressed {
                        self.equip_hotbar(0);
                    }
                }
                DesktopKey::Hotbar2 => {
                    if *pressed {
                        self.equip_hotbar(1);
                    }
                }
                DesktopKey::Hotbar3 => {
                    if *pressed {
                        self.equip_hotbar(2);
                    }
                }
                DesktopKey::Hotbar4 => {
                    if *pressed {
                        self.equip_hotbar(3);
                    }
                }
                DesktopKey::Hotbar5 => {
                    if *pressed {
                        self.equip_hotbar(4);
                    }
                }
            },
        }
    }

    /// Advance hold timers (call each sim frame with dt).
    pub fn tick(&mut self, dt: f64) {
        let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
        if self.primary_down {
            self.primary_hold_s += dt;
        }
    }

    fn sync_block(&mut self) {
        self.block_held = self.rmb_down || self.block_key;
    }

    fn equip_hotbar(&mut self, index: usize) {
        if let Some((_, id)) = DEFAULT_WEAPON_HOTKEYS.get(index) {
            self.weapon_class_id = (*id).into();
        }
    }

    /// Build attack intent from primary **release** (call when LMB goes up).
    ///
    /// `hit_confirmed`: host raycast/hurtbox. If false, still returns an intent
    /// for whiff stamina — pass through to mapper with hit false.
    pub fn attack_on_primary_release(&self, hit_confirmed: bool) -> DesktopAttackIntent {
        let kind = if self.thrust_mod {
            DesktopAttackKind::Thrust
        } else if self.primary_hold_s >= self.config.heavy_hold_s {
            DesktopAttackKind::Heavy
        } else {
            DesktopAttackKind::Light
        };
        DesktopAttackIntent {
            weapon_class_id: self.weapon_class_id.clone(),
            kind,
            mouse_speed_px_s: self.swing_mouse_peak_px_s.max(self.mouse_speed_px_s),
            hold_duration_s: self.primary_hold_s,
            hit_confirmed,
        }
    }

    /// Instant thrust (e.g. middle mouse down while crosshair on target).
    pub fn attack_thrust_now(&self, hit_confirmed: bool) -> DesktopAttackIntent {
        DesktopAttackIntent {
            weapon_class_id: self.weapon_class_id.clone(),
            kind: DesktopAttackKind::Thrust,
            mouse_speed_px_s: self.mouse_speed_px_s,
            hold_duration_s: 0.0,
            hit_confirmed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotbar_switches_weapon() {
        let mut s = DesktopCombatState::new("stone_knife");
        s.apply_event(&DesktopInputEvent::Key {
            key: DesktopKey::Hotbar3,
            pressed: true,
        });
        assert_eq!(s.weapon_class_id, "bronze_spear");
    }

    #[test]
    fn hold_promotes_heavy() {
        let mut s = DesktopCombatState::new("bone_point");
        s.apply_event(&DesktopInputEvent::MouseButton {
            button: MouseButton::Left,
            pressed: true,
        });
        s.tick(0.5);
        s.apply_event(&DesktopInputEvent::MouseButton {
            button: MouseButton::Left,
            pressed: false,
        });
        let intent = s.attack_on_primary_release(true);
        assert_eq!(intent.kind, DesktopAttackKind::Heavy);
    }
}

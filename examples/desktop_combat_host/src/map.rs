//! Map desktop attack intents → shared [`ContactReport`] for `resolve_strike`.

use crate::input::{DesktopAttackIntent, DesktopAttackKind, DesktopCombatConfig};
use xr_combat_host::{ContactKind, ContactReport, WeaponFeel, WeaponFeelPack};

/// Defender-side context the desktop host already knows (block, gear, PVE).
#[derive(Debug, Clone, Default)]
pub struct DesktopTargetContext {
    /// Defender is holding block (their RMB / shield).
    pub defender_blocking: bool,
    /// Shield class id if any.
    pub defender_shield_class_id: Option<String>,
    /// Armor class ids on the hit zone.
    pub defender_armor_class_ids: Vec<String>,
    /// Kit `species_threat` or 1.0.
    pub target_threat: f64,
}

impl DesktopTargetContext {
    /// Humanoid default.
    pub fn humanoid() -> Self {
        Self {
            target_threat: 1.0,
            ..Default::default()
        }
    }

    /// Animal / PVE target from kit threat.
    pub fn animal(threat: f64) -> Self {
        Self {
            target_threat: if threat.is_finite() && threat > 0.0 {
                threat
            } else {
                1.0
            },
            ..Default::default()
        }
    }
}

/// Synthetic impact speed (m/s) from MKB intent + weapon feel.
///
/// Heavier weapons need more mouse energy to reach the same tip speed — a flat
/// analogue of XR inertia without physics sim.
pub fn impact_speed_from_desktop(
    intent: &DesktopAttackIntent,
    weapon: &WeaponFeel,
    config: &DesktopCombatConfig,
) -> f64 {
    let base = match intent.kind {
        DesktopAttackKind::Light => config.light_base_mps,
        DesktopAttackKind::Heavy => config.heavy_base_mps,
        DesktopAttackKind::Thrust => config.thrust_base_mps,
    };

    let mouse = intent.mouse_speed_px_s.max(0.0);
    let mouse_bonus = (mouse / config.mouse_px_per_mps.max(1.0))
        .min(config.max_mouse_bonus_mps)
        .max(0.0);

    let charge_extra = match intent.kind {
        DesktopAttackKind::Heavy => {
            let over = (intent.hold_duration_s - config.heavy_hold_s).max(0.0);
            over * config.charge_mps_per_s
        }
        _ => 0.0,
    };

    // Mass penalty: 1 kg reference; heavier → slightly lower tip speed for same input.
    let mass = weapon.mass_kg.max(0.05);
    let mass_factor = (1.0_f64 / mass.sqrt()).clamp(0.55, 1.35);

    // Length slight bonus for thrust (leverage).
    let length_bonus = match intent.kind {
        DesktopAttackKind::Thrust => (weapon.length_m * 0.15).min(0.6),
        _ => 0.0,
    };

    let speed = (base + mouse_bonus + charge_extra + length_bonus) * mass_factor;
    if speed.is_finite() {
        speed.max(0.0)
    } else {
        0.0
    }
}

fn contact_for_kind(kind: DesktopAttackKind, weapon: &WeaponFeel) -> ContactKind {
    match kind {
        DesktopAttackKind::Thrust => ContactKind::Point,
        DesktopAttackKind::Light | DesktopAttackKind::Heavy => weapon.primary_contact,
    }
}

/// Map a desktop attack into the shared continuous combat [`ContactReport`].
///
/// Returns `None` if the weapon class has no feel binding (host should equip
/// something known). Whiffs (`hit_confirmed == false`) still return a report
/// with reduced speed so `resolve_strike` can charge stamina-only taps.
pub fn map_desktop_attack(
    weapons: &WeaponFeelPack,
    intent: &DesktopAttackIntent,
    config: &DesktopCombatConfig,
    target: &DesktopTargetContext,
) -> Option<ContactReport> {
    let weapon = weapons.get(&intent.weapon_class_id)?;
    let mut speed = impact_speed_from_desktop(intent, weapon, config);
    if !intent.hit_confirmed {
        // Whiff: still spend effort, but treat as sub-threshold tap.
        speed = (weapon.min_impact_speed_mps * 0.5).max(0.0);
    }
    Some(ContactReport {
        weapon_class_id: intent.weapon_class_id.clone(),
        impact_speed_mps: speed,
        contact: Some(contact_for_kind(intent.kind, weapon)),
        defender_blocking: target.defender_blocking,
        defender_shield_class_id: target.defender_shield_class_id.clone(),
        defender_armor_class_ids: target.defender_armor_class_ids.clone(),
        target_threat: if target.target_threat.is_finite() && target.target_threat > 0.0 {
            target.target_threat
        } else {
            1.0
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::DesktopAttackKind;
    use xr_combat_host::{example_data_dir, load_feel_packs};

    #[test]
    fn heavy_faster_than_light_same_mouse() {
        let (w, _) = load_feel_packs(example_data_dir()).unwrap();
        let weapon = w.get("bronze_axe").unwrap();
        let cfg = DesktopCombatConfig::default();
        let light = DesktopAttackIntent {
            weapon_class_id: "bronze_axe".into(),
            kind: DesktopAttackKind::Light,
            mouse_speed_px_s: 1200.0,
            hold_duration_s: 0.1,
            hit_confirmed: true,
        };
        let heavy = DesktopAttackIntent {
            kind: DesktopAttackKind::Heavy,
            hold_duration_s: 0.8,
            ..light.clone()
        };
        let s0 = impact_speed_from_desktop(&light, weapon, &cfg);
        let s1 = impact_speed_from_desktop(&heavy, weapon, &cfg);
        assert!(s1 > s0, "heavy {s1} > light {s0}");
    }

    #[test]
    fn maps_to_contact_report() {
        let (w, _) = load_feel_packs(example_data_dir()).unwrap();
        let intent = DesktopAttackIntent {
            weapon_class_id: "bone_point".into(),
            kind: DesktopAttackKind::Thrust,
            mouse_speed_px_s: 800.0,
            hold_duration_s: 0.0,
            hit_confirmed: true,
        };
        let report = map_desktop_attack(
            &w,
            &intent,
            &DesktopCombatConfig::default(),
            &DesktopTargetContext::animal(1.0),
        )
        .unwrap();
        assert_eq!(report.weapon_class_id, "bone_point");
        assert!(report.impact_speed_mps > 0.0);
        assert_eq!(report.contact, Some(ContactKind::Point));
    }
}

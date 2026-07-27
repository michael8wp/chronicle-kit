//! Continuous strike resolve — **no turns**.
//!
//! The host samples XR hand/controller velocity and collider contact, then
//! calls [`resolve_strike`]. Output is pure [`vital_graph::Action`] lists for
//! attacker and defender bodies (same pipeline as food / travel damage).

use crate::feel::{ArmorFeelPack, ContactKind, WeaponFeel, WeaponFeelPack};
use era_skills::{Profile, Rank};
use vital_graph::Action;

/// Soft skill modifiers. Unskilled still fights (mults ≠ hard gate).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActorCombatMods {
    /// Multiplies outgoing damage (unskilled ≈ 0.55, advanced ≈ 1.0).
    pub damage_out: f64,
    /// Multiplies attacker stamina cost (unskilled tires faster).
    pub stamina_cost: f64,
    /// True if recommended skill is held at basic+.
    pub prepared: bool,
}

impl Default for ActorCombatMods {
    fn default() -> Self {
        Self {
            damage_out: 1.0,
            stamina_cost: 1.0,
            prepared: true,
        }
    }
}

/// Build soft mods from profile + weapon recommendation.
///
/// Missing skill ⇒ still engage, but worse damage and higher stamina drain.
pub fn combat_skill_mods(profile: &Profile, weapon: &WeaponFeel) -> ActorCombatMods {
    let Some(skill) = weapon.recommended_skill_id.as_deref() else {
        return ActorCombatMods::default();
    };
    let rank = profile.skill_ranks.get(skill).copied();
    match rank {
        Some(Rank::Advanced) => ActorCombatMods {
            damage_out: 1.0,
            stamina_cost: 0.9,
            prepared: true,
        },
        Some(Rank::Intermediate) => ActorCombatMods {
            damage_out: 0.85,
            stamina_cost: 1.0,
            prepared: true,
        },
        Some(Rank::Basic) => ActorCombatMods {
            damage_out: 0.7,
            stamina_cost: 1.1,
            prepared: true,
        },
        None => ActorCombatMods {
            damage_out: 0.55,
            stamina_cost: 1.35,
            prepared: false,
        },
    }
}

/// One continuous contact sample from the XR host physics layer.
///
/// Not a “turn offer”: hosts may emit many of these per second.
#[derive(Debug, Clone)]
pub struct ContactReport {
    /// Kit weapon class id being swung / thrust.
    pub weapon_class_id: String,
    /// Impact speed of the contact point (m/s) in world space.
    pub impact_speed_mps: f64,
    /// Which weapon surface hit (host collider tag); defaults to weapon primary.
    pub contact: Option<ContactKind>,
    /// Host already classified active shield block this frame.
    pub defender_blocking: bool,
    /// Optional defender shield class id (for block absorb).
    pub defender_shield_class_id: Option<String>,
    /// Optional armor pieces hit (head/body mitigation stacked lightly).
    pub defender_armor_class_ids: Vec<String>,
    /// Kit animal `species_threat` or `1.0` for humanoids — scales toughness.
    pub target_threat: f64,
}

impl Default for ContactReport {
    fn default() -> Self {
        Self {
            weapon_class_id: String::new(),
            impact_speed_mps: 0.0,
            contact: None,
            defender_blocking: false,
            defender_shield_class_id: None,
            defender_armor_class_ids: Vec::new(),
            target_threat: 1.0,
        }
    }
}

/// Result of one continuous strike sample.
#[derive(Debug, Clone, Default)]
pub struct StrikeResult {
    /// Apply on attacker body (usually stamina).
    pub attacker_actions: Vec<Action>,
    /// Apply on defender body (damage, stamina shock).
    pub defender_actions: Vec<Action>,
    /// Debug / HUD lines (not normative).
    pub notes: Vec<String>,
    /// Final damage dealt after mitigations (0 if tap/whiff).
    pub damage_dealt: f64,
}

fn contact_multiplier(kind: ContactKind) -> f64 {
    match kind {
        ContactKind::Point => 1.15,
        ContactKind::Edge => 1.0,
        ContactKind::Face => 0.75,
    }
}

fn speed_scale(speed: f64, ref_speed: f64) -> f64 {
    let r = ref_speed.max(0.1);
    let ratio = (speed / r).clamp(0.0, 3.0);
    // Slight super-linear reward for committed VR swings.
    ratio.powf(1.15)
}

fn clamp_mitigation(m: f64) -> f64 {
    if !m.is_finite() {
        return 0.0;
    }
    m.clamp(0.0, 0.9)
}

/// Resolve one continuous contact into body actions.
///
/// - Unknown weapon class → empty result + note (host should bind feels).
/// - Below min impact speed → stamina only (tap).
/// - Skill never blocks; use [`combat_skill_mods`] for soft curves.
pub fn resolve_strike(
    weapons: &WeaponFeelPack,
    armor: &ArmorFeelPack,
    report: &ContactReport,
    attacker_mods: ActorCombatMods,
) -> StrikeResult {
    let mut out = StrikeResult::default();

    let Some(weapon) = weapons.get(&report.weapon_class_id) else {
        out.notes.push(format!(
            "no XR feel for weapon class `{}`",
            report.weapon_class_id
        ));
        return out;
    };

    let speed = if report.impact_speed_mps.is_finite() {
        report.impact_speed_mps.max(0.0)
    } else {
        0.0
    };

    let stamina = (weapon.stamina_per_swing * attacker_mods.stamina_cost * (0.75 + 0.25 * speed_scale(speed, weapon.ref_speed_mps)))
        .max(0.0);
    if stamina > 0.0 {
        out.attacker_actions
            .push(Action::SpendStamina { amount: stamina });
    }

    if speed < weapon.min_impact_speed_mps {
        out.notes.push(format!(
            "tap ({speed:.2} m/s < min {:.2}) — stamina only",
            weapon.min_impact_speed_mps
        ));
        return out;
    }

    let contact = report.contact.unwrap_or(weapon.primary_contact);
    let mut damage = weapon.damage_at_ref_speed
        * speed_scale(speed, weapon.ref_speed_mps)
        * contact_multiplier(contact)
        * attacker_mods.damage_out.max(0.05);

    // Threat as toughness: higher threat animals soak more of the same blow.
    let threat = if report.target_threat.is_finite() && report.target_threat > 0.0 {
        report.target_threat
    } else {
        1.0
    };
    damage /= 1.0 + 0.35 * (threat - 0.1).max(0.0);

    let mut absorb = 0.0;
    if report.defender_blocking {
        if let Some(sid) = &report.defender_shield_class_id {
            if let Some(shield) = armor.get(sid) {
                absorb += clamp_mitigation(shield.block_absorb);
                if shield.stamina_on_block > 0.0 {
                    out.defender_actions.push(Action::SpendStamina {
                        amount: shield.stamina_on_block,
                    });
                }
                out.notes
                    .push(format!("blocked with {} absorb={:.2}", sid, shield.block_absorb));
            }
        } else {
            // Bare block / unarmed parry host flag.
            absorb += 0.35;
            out.notes.push("blocked without bound shield".into());
        }
    }

    let mut mit = 0.0;
    let mut hit_stamina = 0.0;
    for aid in &report.defender_armor_class_ids {
        if let Some(a) = armor.get(aid) {
            mit += clamp_mitigation(a.mitigation);
            hit_stamina += a.stamina_on_hit.max(0.0);
        }
    }
    // Soft stack cap so layered armor does not null everything.
    mit = clamp_mitigation(mit.min(0.75));
    absorb = clamp_mitigation(absorb);

    let reduced = damage * (1.0 - absorb) * (1.0 - mit);
    let reduced = if reduced.is_finite() {
        reduced.max(0.0)
    } else {
        0.0
    };

    if reduced > 0.05 {
        out.defender_actions
            .push(Action::TakeDamage { amount: reduced });
        out.damage_dealt = reduced;
    }
    if hit_stamina > 0.0 && reduced > 0.05 {
        out.defender_actions
            .push(Action::SpendStamina { amount: hit_stamina });
    }

    if !attacker_mods.prepared {
        out.notes
            .push("unprepared: soft damage/stamina penalty only".into());
    }
    out.notes.push(format!(
        "{:?} @ {speed:.1} m/s → dmg {reduced:.2} (raw {damage:.2})",
        contact
    ));

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{example_data_dir, load_feel_packs};
    use era_skills::{mint_arrival, mint_background, ContentPack, MintConstraints};

    fn packs() -> (WeaponFeelPack, ArmorFeelPack) {
        load_feel_packs(example_data_dir()).unwrap()
    }

    #[test]
    fn unskilled_may_strike_harder_target() {
        let (w, a) = packs();
        let content = ContentPack::load_dir(era_skills::workspace_data_dir()).unwrap();
        let blank = mint_arrival(&content, "NEO", 9).unwrap();
        let spear = w.get("bone_point").unwrap();
        let mods = combat_skill_mods(&blank, spear);
        assert!(!mods.prepared);
        assert!(mods.damage_out < 1.0);

        let r = resolve_strike(
            &w,
            &a,
            &ContactReport {
                weapon_class_id: "bone_point".into(),
                impact_speed_mps: 5.0,
                contact: Some(ContactKind::Point),
                defender_blocking: false,
                defender_shield_class_id: None,
                defender_armor_class_ids: vec![],
                target_threat: 1.0, // bear-level host would pass species_threat
            },
            mods,
        );
        assert!(r.damage_dealt > 0.0, "unskilled still deals damage");
        assert!(!r.attacker_actions.is_empty());
    }

    #[test]
    fn shield_block_reduces_damage() {
        let (w, a) = packs();
        let open = resolve_strike(
            &w,
            &a,
            &ContactReport {
                weapon_class_id: "bronze_spear".into(),
                impact_speed_mps: 5.0,
                contact: Some(ContactKind::Point),
                defender_blocking: false,
                defender_shield_class_id: None,
                defender_armor_class_ids: vec![],
                target_threat: 1.0,
            },
            ActorCombatMods::default(),
        );
        let blocked = resolve_strike(
            &w,
            &a,
            &ContactReport {
                weapon_class_id: "bronze_spear".into(),
                impact_speed_mps: 5.0,
                contact: Some(ContactKind::Point),
                defender_blocking: true,
                defender_shield_class_id: Some("leather_shield".into()),
                defender_armor_class_ids: vec![],
                target_threat: 1.0,
            },
            ActorCombatMods::default(),
        );
        assert!(blocked.damage_dealt < open.damage_dealt);
    }

    #[test]
    fn hunter_better_than_blank_on_same_swing() {
        let (w, a) = packs();
        let content = ContentPack::load_dir(era_skills::workspace_data_dir()).unwrap();
        let blank = mint_arrival(&content, "NEO", 3).unwrap();
        let hunter = mint_background(
            &content,
            "NEO",
            4,
            &MintConstraints {
                occupation_id: Some("job_big_game_hunter".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let weapon = w.get("bone_point").unwrap();
        let report = ContactReport {
            weapon_class_id: "bone_point".into(),
            impact_speed_mps: 4.5,
            contact: Some(ContactKind::Point),
            defender_blocking: false,
            defender_shield_class_id: None,
            defender_armor_class_ids: vec![],
            target_threat: 0.85,
        };
        let d0 = resolve_strike(&w, &a, &report, combat_skill_mods(&blank, weapon)).damage_dealt;
        let d1 = resolve_strike(&w, &a, &report, combat_skill_mods(&hunter, weapon)).damage_dealt;
        assert!(d1 >= d0, "hunter dmg {d1} should be >= blank {d0}");
    }
}

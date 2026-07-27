# XR combat host (example)

**Reference host library** for **continuous VR/AR combat** on top of chronicle-kit.

## Platform choice (pinned)

| Priority | Platform | Combat model |
|----------|----------|--------------|
| **1 — primary** | VR / AR (OpenXR, WebXR, Meta, etc.) | Continuous: hand/controller **velocity + colliders** → strikes |
| **2** | Flat mouse/keyboard | Same resolve API — see [`desktop_combat_host`](../desktop_combat_host) |
| **not primary** | Turn-based / multipass offer–counter | Optional later abstraction; **not** the design center |

chronicle-kit remains non-visual: **item class ids**, skills, body channels, animal threat.  
This example owns **weapon feel** (mass, reach, swing curves) and **strike resolve**.

## Rules aligned with the kit

- **Engagement is never skill-gated** — blank arrivals may spear a bear.
- Skill only soft-modulates damage out and stamina cost.
- Output is always pure `vital_graph::Action` (`TakeDamage`, `SpendStamina`, …).
- No separate “battle mode” on the body timeline.

## Loop

```text
XR tracking (host)
  → ContactReport { weapon_class_id, impact_speed_mps, block?, armor[] }
  → combat_skill_mods(profile, weapon_feel)   // soft only
  → resolve_strike(...)
  → BodyState::apply for attacker + defender
  → optional tick (bleed DoT, fatigue)
```

## Data

| File | Role |
|------|------|
| `data/weapon_feel.json` | Bind kit weapon/tool class ids → XR feel |
| `data/armor_feel.json` | Bind kit armor/shield class ids → mitigation / block |

Portable goods still use kit ids (`bronze_spear`). Feel is **host brand**.

## Run

```bash
cargo run -p xr_combat_host
cargo test -p xr_combat_host
```

## What hosts implement next

1. Map controller tip velocity → `impact_speed_mps`.
2. Tag colliders: edge / point / face / shield.
3. Instance meshes by `item_class_id` + grip.
4. Haptics from `mass_kg` × speed; audio by `ContactKind`.
5. PvE: `may_engage_species` always; pass `species_threat` into `target_threat`.

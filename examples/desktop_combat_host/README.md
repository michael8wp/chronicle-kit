# Desktop combat host (mouse/keyboard example)

**Flat-screen host** that maps **mouse/keyboard** into the **same** continuous combat pipeline as [`xr_combat_host`](../xr_combat_host).

```text
MKB events → DesktopAttackIntent → ContactReport → resolve_strike → BodyState::apply
```

Weapon/armor **feel** and strike math are shared (`xr_combat_host` data + API).  
This crate only owns **input mapping**.

## Bindings (reference)

| Input | Action |
|-------|--------|
| **1–5** | Weapon hotbar (`stone_knife` … `herding_staff`) |
| **LMB click** | Light attack |
| **LMB hold → release** | Heavy / charged (hold ≥ ~0.35s) |
| **MMB** or **thrust mod + LMB** | Thrust (point contact) |
| **RMB** / block key | Block (defender flag for resolve) |
| **Mouse move while swinging** | Adds synthetic impact speed (px/s → m/s) |

Not turn-based: emit intents on animation contact or button release every frame the host wants.

## Shared vs host-specific

| Shared (`xr_combat_host`) | Desktop-only |
|---------------------------|--------------|
| `weapon_feel.json` / `armor_feel.json` | `DesktopInputEvent`, hotbar |
| `resolve_strike`, `combat_skill_mods` | `map_desktop_attack`, charge/mouse curves |
| Engagement never skill-gated | Same |

## Run

```bash
cargo run -p desktop_combat_host
cargo test -p desktop_combat_host
```

## Engine wiring (real host)

1. `winit` / Unity / Godot input → `DesktopInputEvent`.
2. Each frame: `state.tick(dt)` + `apply_event`.
3. On LMB release (or melee animation event): `attack_on_primary_release(raycast_hit)`.
4. `map_desktop_attack` → `resolve_strike` → apply to bodies.
5. Optional: same feel pack path as XR so one balance file serves both platforms.

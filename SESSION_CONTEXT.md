# chronicle-kit — session handoff

**Purpose:** Resume work in this repo without importing the full multi-project chat history.  
**Canonical path:** `C:\Projects\chronicle-kit`  
**Note:** Much design/impl was done while the agent workspace was still `greenline-plants`; product code lives **here**.

**Last updated:** 2026-07-26 (approx; continue from git status if unsure)

---

## Product (locked intent)

- **Non-visual continuous sim core** for open-world / **MMO-able** hosts (VR/AR/mobile/desktop/server).
- **Not** a renderer, **not** the multiplayer service (no accounts/sockets in this repo).
- **Not** turn-based RPG framework; active + passive effects share one `apply` / `tick` timeline (**no battle mode**).
- Host owns: art, UI, dialogue, netcode, prices/shops presentation.
- Library owns: identity, skills, heritage bias, context majority floor, body channels, practice/atrophy, use gates.

**One-liner:** historical identity mint + world context + continuous body math; embeddable; community tech climate is **not** assumed stable.

---

## Crates

| Crate | Role |
|-------|------|
| `era_skills` | Content pack, `mint` / `mint_with_heritage`, heritage lineage, **atrophy**, skill→tech unlocks |
| `vital_graph` | Channels, instant actions, **ongoing effects**, `tick` |
| `chronicle_join` | Spawn, food resolve, **context** / `can_use` / `derive_tech_flags` |
| `tools/validate_content` | Schema + closed-world validate |
| `tools/chronicle_devui` | **Dev-only** full GB-color TUI (party, talk stubs, growth, can_use) — does **not** ship |
| `examples/mint_and_tick` | Golden vertical slice |
| `docs/standard/` | **Interop standard**: Passport + Community Climate (Core/Economy/Body modules) |

---

## Key mechanics (do not re-litigate lightly)

### Mint
- ChaCha8Rng seed-only; occupation uniform (or heritage tag bias).
- Core = job skills + prereq closure; **interlink extras** weighted; **ranks** rolled by band.
- `mint` = orphan; `mint_with_heritage` optional submerged bias.
- **`unassigned: true`** / **`mint_arrival`** → no occupation, empty skill sheet (PC default).
- **`mint_background`** → occupational NPCs for local economy fill.
- **Residency:** `enter_as_traveler` / `become_resident` / `leave_community`; display `"Resident · {id}"`.
- **Local context:** `derive_community_context` with density (`min_sample_size`, fraction, min_holders); residents-only by default — not global tech.

### Learn / tech path mentorship
- `tech_skill_path`, `rank_mentors_for_path`, `learn_skill` / `learn_from_mentor_pass`.
- Blank arrivals learn prereq-ready skills from closest mentor on a path the majority still lacks.
- Re-derive context after learners unlock tech → floor can **rise** (inverse of atrophy forget).

### Heritage (Appendix C)
- Compact bias: affinity, rank floors, tag bias, strength — **not** full skill clone.
- `derive_heritage`, `blend_heritage`, `simulate_lineage`.
- Opacity: no player “jealousy meter”; uneven outcomes are intentional.

### Context (Appendix B) — majority floor, not bleeding edge
- Skills declare `simulation.unlocks_tech`.
- `derive_tech_flags(pack, profiles, min_fraction=0.80)`: tech in context iff ≥80% of sample unlock it.
- Elite minority does **not** set world floor.
- `TechAccess::RequireContext` vs `ContextOrPersonalUnlock` (frontier → `Allowed.frontier`, default ×1.15 eff).
- Hand JSON under `data/contexts/` = offline samples; live hosts should re-derive.

### Atrophy / unstable community
- `record_skill_use` / `atrophy_unused_skills` (Advanced→…→Basic→drop).
- Idle default 1000 host ticks; missing last_used = 0.
- Re-derive context after population atrophy → foundations can **leave** majority floor while practiced modern skills remain (frontier specialists).

### Growth from practice
- `practice_skill` / `apply_skill_growth` (Basic→Intermediate→Advanced cap).
- Default `uses_per_promotion = 5`; `skill_practice` resets on promote/demote/drop.
- Prefer `practice_skill` when host actions both train and prevent atrophy.

### Continuous body
- Instant: Eat, TakeDamage, Heal, SpendStamina, Rest, StartEffect, CancelEffect.
- Tick: base metabolism then ongoing effects; no in/out combat split.

### Content growth rule
- **Occupation counts grow geometrically era→era (×2 default).**
- NEO: **13** jobs (hunter/knapper/forager adventure lean), **15** skills.
- BRZ: **22** jobs (guard/armorer/patrol adventure lean), **20** skills.
- Next era target: keep growing toward pre-industrial.
- Pack `content_version`: **0.3.2** (check `data/pack.json`).
- **Item classes** (`data/items/`): food, drink, weapon, tool, container, material — support occupations + craft outputs.

---

## Explicitly deferred

| Item | Status |
|------|--------|
| Multipass combat offer/counter/resolve | Design Appendix A only — **keep deferred** while economy/labor climate is priority |
| FFI / Unity package | Deferred until library more mature (user choice) |
| MMO hosting, accounts, netcode | Host forever |
| Dialogue | Host forever |
| Full market prices/inventory sim | Host (or later); library = competence + tech climate |
| Skill **growth** / rank-up from use | **Implemented** (`practice_skill`, `GrowthConfig`) |
| Unassigned mint + learn/mentor path | **Implemented** |
| Occupation stages (apprentice → qualified) | **Implemented** (`enter_apprentice`, `advance_occupation`) |
| Context-gated jobs | Partial: `requires_context_tech` on occupations + career APIs |
| Resources / currency / craft / commission | **Implemented** |
| Economy health + era transition readiness | **Implemented** |
| Host integration doc + economy_slice example | **Implemented** |
| Pre-industrial content expansion | After polish; logic DoD largely met |

---

## Agreed next direction (not combat)

User preference (latest):

1. Combat put off **as long as reasonable**.
2. Prefer **robust NPC labor / tech climate** for “any RPG-style” host.
3. Host develops dialogue.
4. NPCs should **increase skills** and **open advanced skills/occupations** as players push the tech tree and majority context advances.
5. Community is **not** assumed stable (atrophy + context drop already support this).

**Suggested implement order when coding resumes:**

1. ~~Phases 1–5 logic DoD~~ **done** (careers, resources, craft, labor/era gates, host doc).  
2. Optional: more climate/economy goldens; denser pre-industrial content.  
3. Combat / FFI deferred.

---

## How to run

```bash
cd C:\Projects\chronicle-kit
cargo test --locked
cargo run -p validate_content -- data
cargo run -p mint_and_tick
cargo run -p chronicle_devui    # full GB playground; SEED village → TALK; Q/Esc quit
```

---

## Docs map

| Doc | Contents |
|-----|----------|
| `docs/design.md` | Canonical design; Appendices A combat, B context, C heritage |
| `docs/content-port.md` | Slugs, inventories, geometric occupation rule |
| `CLAIMS.md` | S1–S10 software claims; forbidden physics claims |
| `README.md` | Product intent + devui note |
| **This file** | Session resume for agents/humans |

---

## Resume prompt (paste for a new session)

> Open `C:\Projects\chronicle-kit`. Read `SESSION_CONTEXT.md`. Continue from agreed next work: context-gated occupations + NPC retrain; unassigned/learn/mentor path is done; combat stays deferred; devui is enough. Do not re-scaffold FFI unless asked.

---

## Greenline-plants

Unrelated workspace (`C:\Users\micha\greenline-plants`). Do not mix product claims. Chronicle work is only under `C:\Projects\chronicle-kit`.

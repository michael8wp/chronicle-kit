# chronicle-kit — session handoff (compact differential)

**Updated:** 2026-07-29  
**Pack:** `0.5.2` · **GitHub:** `git@github.com:michael8wp/chronicle-kit.git` (**private**)  
**Paths:** worktree `…\worktrees\projects-chronicle-kit\chronicle-kit-2` · sync with `C:\Projects\chronicle-kit` via `git pull`  
**SSH:** `id_ed25519_github` → GitHub user **michael8wp** · `gh` logged in (keyring)

---

## Product (locked)

Non-visual **continuous sim middleware** for open-world / MMO-able hosts.  
**Not** renderer, accounts, netcode, dialogue, or battle-mode combat.  
**One-liner:** mint + local majority climate + optional body/economy/places…; embeddable.

**SoR:** content pack = vocabulary; sim authority = live Profile/body/books; host = art/AI; platform = login.  
**Modularity:** flagship may use all modules; **no title must**. Normative: `docs/standard/module-boundaries.md`.

---

## Git differential (since 0.4.0 tip `11f7e5c`)

| Commit | Summary |
|--------|---------|
| **`361137b`** | **feat(0.5.1):** IRN pack; platform modules through §7; snapshot extensions; kit_sandbox + combat hosts; claims S22–S39 |
| **`d1ae5b7`** | Drop TSTN/physics renunciation baggage from CLAIMS/docs/CI |
| **`50832a3`** | Content format not locked to greenline/JSON ideology (JSON still current loaders) |
| **`897b0e7`** | **module-boundaries.md** normative rings + seams + add-module checklist |
| **`c8adbaf`** | **persona anchors** + NPC spawn plan types; `persona-anchors-v1.md` |
| **`f906463`** | compact SESSION_CONTEXT differential |
| **`a8feff0`** | **feat(0.5.2):** occupation influence (mild BRZ+ place prior; NEO off) |

Working tree should be **clean** on `master`…`origin/master` after pull.

---

## Crates / examples

| Crate | Role |
|-------|------|
| `era_skills` | Content, mint, careers, residency, passport |
| `vital_graph` | Body channels, apply/tick |
| `chronicle_join` | Join + all optional modules below |
| `examples/kit_sandbox` | Rules lab REPL (not a ship game) |
| `examples/xr_combat_host` · `desktop_combat_host` | Continuous combat → Actions |
| `validate_content` | Schema + closed-world |

### chronicle_join modules (implemented)

`context` · `community` · `spawn` · `resources` · `craft` · `labor` · `items` · `ecosystem` · `defense` · `social` · `governance` · `balance` · `snapshot` (+ **extensions v1**) · `inventory` · `calendar` · `place` · `contracts` · `conflict` · `knowledge` (§7) · **`persona`** (anchors only)

### Persona anchors (new)

- **Types:** `PersonaAnchors`, `NpcSpawnRequest`, `NpcSpawnPlan`, `HostNpc`, `plan_npc_spawn`  
- **Rule:** kit **never** depends on PDS; generators fill anchors (`system_id` = `none|generic|host|pds|…`)  
- **Fields:** tags, axes (e.g. `hexaco.*` hints), `stress` 0=ease→1=strain, opaque `payload`  
- **Doc:** `docs/standard/persona-anchors-v1.md` (9-step NPC sequence)  
- **PDS** is separate local design → future **example host**, not kit Core  

---

## Content `0.5.2` (counts)

- NEO 27 skills / 25 jobs · BRZ 24 / 28 · IRN 24 / 25 · **75** skills · **78** jobs  
- Animals **15** (incl. IRN horse/pig/fox/wild_ass) · foods **4** (grain+water+meat+milk)  
- BRZ transition → **IRN** · golden seed **42** → `job_shelter_builder`  
- **Occupation influence:** optional `resource_affinity`; intensity NEO **0** · BRZ+ base **0.3** · lead BRZ **0.5** / IRN **0.7** / CLA+ **0.85**  
- Doc: `docs/standard/occupation-influence-v1.md` · claim **S40** · sandbox `balance influence` / `mint influence`  
- Leadership **amplifies** intensity only (not a gate); seat→leadership wiring still optional host/Institutions  

---

## Module boundaries (do not weld)

**Rings (inward deps only):** Core → social → body/combat → goods → world structure → institutions → host forever  

**Three seams:**  
1. **Climate** = place + who counts (sample; need not be full combat roster)  
2. **Live person** = Profile career/competence continuum  
3. **Combat** = mostly host energy → optional body Actions  

**Doc:** `docs/standard/module-boundaries.md` — checklist before new modules.

---

## Platform path status

| Track | Status |
|-------|--------|
| IRN → snapshot → inventory → calendar → place → contracts → conflict → §7 | **Landed** |
| Snapshot extensions v1 | stocks, ledger, places, treasuries, calendar, contracts, conflicts, archive, social, dens |
| Doc scrub (no TSTN/LIGO renunciation lists) | **Done** |
| Content format | JSON **current** loaders; **not** product lock |
| Greenline-plants | Separate private repo `michael8wp/greenline-plants` |

---

## PDS / personality (OFF GitHub)

| Item | Path / note |
|------|-------------|
| Project | `C:\Projects\psychocosmic-dodecadic\` (**local only**) |
| Design | `docs/design.md` — pre-v1 sketch; **believability** not truth claims |
| Hope | Traits when well vs poorly; geometry = mnemonic store/sort; TTRPG-**style** procedures (not D&D product); automate for **computer games** |
| Retained wheel sketch | **PDS** 12×30° summer light / winter shadow; HEXACO+inverses; Sun/Rising/Setting **50/30/20** |
| Source chat | Share `…/cafbd9e4-c5de-4ebc-bd23-b7bf2c4b3ba9` · dump id `87f92259-…` · raw export under Grok Conversations Dump |
| Ownership | **Host** fills `PersonaAnchors`; future example host embeds kit + PDS |

Grok full export (all convos):  
`C:\Projects\Grok Conversations Dump\9ebb9d8c-5602-4907-9a3d-d22a4cc3a01f\`  
(backend JSON ~94MB under `ttl\30d\export_data\…\prod-grok-backend.json`)

---

## Interview locks (compressed — details in docs/standard/*)

- **Snapshot:** schema v1 + content_version; seed@content actor key; MP import may `RequireServerId`  
- **Inventory:** class stacks + provenance; actor + treasury bag; all-or-nothing transfer  
- **Calendar:** tick authority; year/season/day; seasonal crop/hunt/campaign factors  
- **Place:** place_id ≡ community; authority-local graph; spawn pool; no era-specific civil calendars  
- **Contracts:** delivery/debt/tribute; fulfill settles; host breach  
- **Conflict:** host-reported harm/theft/breach/insult; standing+cohesion+feud  
- **§7:** quality, archive access, forge/inspect (not courts)  
- **CLAIMS:** software S1–S39 only; **no** physics renunciation lists  

---

## Explicitly deferred

| Item | Status |
|------|--------|
| Thin MVP presentation host (Godot/etc.) | After sandbox round-out |
| FFI / Unity package | Later |
| Multipass combat as primary | No — continuous XR/desktop path |
| PDS implementation / game automation | Host track; not kit Core |
| Ship-game sandbox | **Never** — kit_sandbox stays rules lab |

---

## Development order (locked)

1. Round out kit via **kit_sandbox** (API → HostWorld → command → coverage → test)  
2. Playtest/content in sandbox  
3. Thin MVP host only after  
4. Optional host personality (PDS) beside kit via anchors  

---

## Run

```bash
cd C:\Projects\chronicle-kit   # or worktree
cargo test --locked
cargo run -p validate_content -- data
cargo test -p kit_sandbox
cargo run -p kit_sandbox -- demo
```

---

## Docs map (where to look)

| Path | Role |
|------|------|
| `docs/standard/module-boundaries.md` | Rings, SoR, seams, non-breaking growth |
| `docs/standard/persona-anchors-v1.md` | NPC spawn sequence + anchors |
| `docs/standard/*-v1.md` | Per-module contracts |
| `docs/host-integration.md` | Host embedding |
| `CLAIMS.md` | S-tier software claims |
| **This file** | Token-saving resume for agents |

---

## Resume prompts

**Kit:**  
> Open chronicle-kit worktree or `C:\Projects\chronicle-kit`. Read `SESSION_CONTEXT.md` + `docs/standard/module-boundaries.md`. Maximize `kit_sandbox`; new kit API → HostWorld + command + coverage + test. Do not fuse climate/body/combat. Do not add PDS into kit Core.

**Persona / host:**  
> Read `docs/standard/persona-anchors-v1.md` and `C:\Projects\psychocosmic-dodecadic\docs\design.md`. PDS is host-only; fills `PersonaAnchors`; kit stays generator-agnostic.

**Do not re-open:** TSTN/physics renunciation docs; greenline as format law; forcing all modules for Core; GitHub for PDS.

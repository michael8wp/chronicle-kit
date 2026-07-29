# chronicle-kit — session handoff (compact)

**Canonical:** `C:\Projects\chronicle-kit`  
**Updated:** 2026-07-27 · pack **`0.5.1`** (IRN Iron Age + platform modules through §7)

---

## Product (locked)

Non-visual **continuous sim core** / interop middleware for open-world & **MMO-able** hosts.  
**Not** renderer, accounts, netcode, dialogue, or battle-mode combat.  
Host owns art/UI/presentation; library owns identity, skills, local climate, body channels, economy competence.

**One-liner:** mint + local majority tech floor + continuous body + portable goods/passport; embeddable.

---

## Crates

| Crate | Role |
|-------|------|
| `era_skills` | Content, mint/arrival/background, heritage, atrophy/growth, learn/mentors, career stages, residency, passport |
| `vital_graph` | Channels, apply/tick, ongoing effects (no combat split) |
| `chronicle_join` | Spawn, context, community, items/craft/economy, ecosystem, defense, social, governance, balance, snapshot, inventory, calendar, place, contracts, conflict, knowledge (§7) |
| `validate_content` | Schema + closed-world |
| `chronicle_devui` | Dev TUI only |
| `examples/xr_combat_host` | **VR/AR continuous combat** host lib (feel bindings → strikes) |
| `examples/desktop_combat_host` | **Mouse/keyboard** host — maps MKB → same `ContactReport` / resolve |
| `examples/kit_sandbox` | **Integrated host** — full kit session + desktop combat commands (dev vehicle) |
| `docs/standard/` | Passport + Community Climate interop surface |

---

## Mechanics (stable — don’t re-litigate)

| Area | Behavior |
|------|----------|
| **Mint** | Seed RNG; `mint` / `mint_with_heritage`; **`mint_arrival`** = unemployed PC; **`mint_background`** = job NPC |
| **Residency** | traveler ↔ resident; density defaults to **residents only** |
| **Context** | ≥**80%** sample unlocks tech floor; local community, not global ladder |
| **Learn** | prereq path + mentors; re-derive climate after unlocks |
| **Atrophy / growth** | idle demote/drop; `practice_skill` promote |
| **Careers** | apprentice → qualified; optional context-gated jobs |
| **Economy** | resources, currency, recipes, labor health, multi-factor era readiness |
| **Items** | class ids mandatory for portable goods; domain/family/supersedes |
| **Body** | one timeline for instant + ongoing |
| **Animals / PVE** | `data/animals/` + `AnimalPack`; `balance_ecosystem(…)` densities; **engagement never skill-gated** (certain death is player choice); recommended hunt skill is advisory only; host runs encounters |
| **Knowledge media** | Scrolls (NEO+), tablets/books (BRZ+): inscribe needs **source + writer + materials**; study relearns after atrophy; **quality + forge/inspect (§7)**; NEO no library; BRZ storehouse; IRN+ libraries |
| **Community defense** | NPC roster scored (warden/guard/hunter); predator pressure from ecosystem; `defend resolve` held/broken → density/stock/stamina |
| **Social (optional)** | Standing + cohesion; **Off by default**. PC **and** NPC: multi-community standing → dual residencies → soft **empire influence**; not alignment |
| **Governance** | Per-community climate + treasury; tax/tribute; executive seats era-progressive; `seatseek` AI |
| **Biome balance** | Resource abundance × biomes × richness; scaled floors/levies; `balance audit/seed/tax` |

### Content snapshot `0.5.1`

- **NEO** 25 jobs / 27 skills · **BRZ** 28 / 24 · **IRN** 25 / 24 · totals **75** skills, **78** jobs  
- **IRN (Iron Age):** bloomery/iron forge, dual money, literacy/library, iron plow/roads, light infantry/levy  
- **0.5.1 polish:** IRN animals (horse, pig, fox, wild ass); foods water/meat/milk; golden content_version bump  
- BRZ → **IRN** · golden seed **42** → `job_shelter_builder`  
- **Snapshot extensions v1:** stocks, ledger, places, treasuries, calendar, contracts, conflicts, archive, social, dens

### Interview locks (IRN + platform path)

1. Era id **IRN**; BRZ→IRN; min pack ≈ BRZ density; tone = working metal + denser states  
2. Dual money (ledger + silver/copper weight + coin)  
3. Tools + levy + light war crafts  
4. Literacy path + libraries in IRN  
5. Sequence: IRN content first, then platform gaps through §7 — **landed**  
6. §7: document quality + archive access + **forgery resolve** (forge/inspect; not courts)  

### Interview locks (World Snapshot v1)

1. Goal: **multiplayer authority dump**  
2. Versioning (agent choice): **schema v1 + content_version** (strict match on import when host asks)  
3. Actor key: **seed + content_version**  
4. Core fields: profiles + bodies + active community (+ clocks)  
5. Implemented: `chronicle_join::snapshot` + sandbox `snapshot export|import|roundtrip`

### Interview locks (Inventory bag v1)

1. Portable **instance bag** (item classes), not shop UI  
2. Line = **class_id + qty + provenance**; stack by class only (first provenance wins)  
3. Owners: **actor bag** + **community treasury bag**  
4. Transfer **all-or-nothing**; craft outputs → bag; item levy → treasury bag  
5. Snapshot **v1.1** additive `inventory` on actors (treasury bags still host/extensions until v2)  
6. Implemented: `chronicle_join::inventory` + sandbox `bag` / `give` / `bag tax` + craft deposit  

### Interview locks (Calendar v1)

1. **Full seasonal sim** — crop / hunt / campaign / forage factors, lean seasons, festival windows  
2. **`world_tick` authority** — pure projection; snapshot still tick-based  
3. Granularity: **year + season + day_of_season**  
4. Config: **defaults + host override**; **no era-specific calendars** (mixed-era multi-community)  
5. Implemented: `chronicle_join::calendar` + sandbox `date` / season jumps; seed & hunt & levy use factors  

### Interview locks (Place × authority / deployment)

1. **Logical place ids** (A) — `port_ash`, not `s7_port_ash`; host directory maps place → `server_id`  
2. **Dual residency / empire = same server only** — in-game multi-settlement, not cross-server empire  
3. **Cross-server** = host **transfer** for events/tournaments (instanced authority), not seamless open-world walk or permanent dual residency  
4. **Spawn pool** of place_ids; host picks `(server_id, place_id)` for new PCs  
5. **Multiplayer snapshot import requires `authority.server_id`** (`AuthorityImportPolicy::RequireServerId`); sandbox lenient  
6. Doc: `docs/standard/place-authority-v1.md`; API: `import_world_snapshot_with`  

### Interview locks (Place graph v1)

1. **`place_id` ≡ `community_id`** — climate/residency/treasury unchanged keys  
2. Graph is **authority-local**; edges = travel_ticks (road/trail/…); Dijkstra path  
3. Biomes **on nodes**; host caches active place biomes  
4. **`parent_id` optional** — host grouping only, no kit hierarchy rules  
5. `spawn: true` marks spawn-pool members; kit does not move actors  
6. Implemented: `chronicle_join::place` + sandbox `places` / `path` / `go`  

### Interview locks (Contracts v1)

1. Obligations + settlement: **open → fulfilled | breached | cancelled**  
2. Parties: **actor** or **community**; kinds **delivery / debt / tribute**  
3. Settle **on fulfill** (no escrow); `due_tick` + host **breach** (no auto-crime)  
4. Terms: currency / resource / item; optional `recipe_id` on delivery  
5. Implemented: `chronicle_join::contracts` + sandbox `contract *`  

### Interview locks (People-conflict v1)

1. **Incident hooks + social fallout** — not multipass PvP, not crime courts  
2. Host reports **after** combat/theft/breach; kit does **not** roll people damage  
3. Kinds: **harm / theft / breach / insult**; fallout: **standing + cohesion + feud**  
4. Authority-local `ConflictBook`; parties actor or community  
5. Implemented: `chronicle_join::conflict` + sandbox `conflict *`; contract breach → incident  

### Interview locks (§7 information / truth v1)

1. **Document quality + archive access + forgery resolve** (not courts/propaganda)  
2. Quality from **writer rank + medium**; study needs legibility (q ≥ 0.25)  
3. Archive: era institution + **standing gate** when social On; deposit/consult/withdraw  
4. **Forgery**: forge without source skill; inspect → Genuine / Undetected / Detected  
5. Implemented: extended `knowledge` + sandbox `forge` / `inspect` / `archive deposit|withdraw`  

### Platform path

Platform gap chain through §7 is **landed**. Content polish **0.5.1** + **Snapshot extensions v1** shipped.  

**Module boundaries:** `docs/standard/module-boundaries.md` (normative rings, SoR, climate ≠ body ≠ combat seams, add-module checklist).

---

## Explicitly deferred

| Item | Status |
|------|--------|
| Full multipass combat tables | Optional; **not** primary |
| **VR/AR continuous combat** | `examples/xr_combat_host` (weapon feel + strike → Actions) |
| **Desktop MKB combat** | `examples/desktop_combat_host` (same resolve; mouse/keyboard mapping) |
| **Integrated sandbox host** | `examples/kit_sandbox` — mint/body/ecosystem/economy/combat/passport REPL |
| FFI / Unity package | Until library more mature |
| MMO hosting / dialogue / shop UI | Host forever |
| Animal encounter presentation | Host (kit: threat + yields + densities; never skill-gates engage) |

---

## Development order (locked)

1. **Finish rounding out chronicle-kit via `kit_sandbox`** — every kit API gets a `HostWorld` method + command + `coverage` line + test.  
2. Playtest / content polish (biomes, species, feel packs) **in the sandbox**.  
3. **Only then** a thin MVP presentation host (Godot/etc.) — not before.  
4. FFI / multipass / full games stay deferred.

**Do not** turn `kit_sandbox` into a ship game; maximize it as the rules lab.

---

## Run

```bash
cd C:\Projects\chronicle-kit
cargo test --locked
cargo run -p validate_content -- data
cargo test -p kit_sandbox
cargo run -p kit_sandbox -- demo
cargo run -p kit_sandbox -- coverage
cargo run -p chronicle_devui
```

---

## Docs map

| Path | Role |
|------|------|
| `docs/design.md` | Canonical design (A combat deferred, B context, C heritage) |
| `docs/standard/*` | Interop modules |
| `docs/host-integration.md` | Host embedding |
| `CLAIMS.md` | S1–S22 software claims |
| **This file** | Compact resume for agents |

### Ecosystem API (hosts)

```text
AnimalPack::load_dir(data/animals)
balance_ecosystem(&pack, &EcosystemInput { biome_tags, climate, people, hunt_pressure_scale })
may_engage_species(...)           // always true — never skill-gate
has_recommended_hunt_skill(...)   // soft tip / yield hint only
harvest_yields(animal) / species_threat(animal)
```

Relative densities only — host multiplies by area/seed for spawns.

---

## Resume prompt

> Open `C:\Projects\chronicle-kit`. Read `SESSION_CONTEXT.md`. **Maximize `kit_sandbox`** to finish kit round-out before any thin MVP host. Rule: new kit API → HostWorld + command + coverage + test. No ship-game sandbox; combat continuous; engagement never skill-gated.

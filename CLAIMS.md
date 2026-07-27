# Claims registry — chronicle-kit

**Status:** Active software project (v0). Software claims only.

| Tier | Meaning |
|------|---------|
| **S — Software** | Code does this on a machine |
| **N — Numerical** | Deterministic sim outputs under fixed seed + content (in-simulator) |
| **H — Hypothesis** | Game design / historical framing ideas |
| **X — Forbidden** | Must not appear as product claims |

## S — Supported (target v0)

| ID | Claim |
|----|--------|
| S1 | `era_skills::mint` produces a `Profile` from era + seed + constraints |
| S2 | Content pack loads from strict JSON; CI rejects `//` comments and dangling skill refs |
| S3 | `vital_graph` applies pure-numeric actions and passive ticks to channel balances |
| S4 | `chronicle_join::spawn` maps Profile → BodyState; host resolves foods to actions |
| S5 | Golden fixture for seed 42 mint→spawn→eat→damage→tick is deterministic within f64 abs eps 1e-9 |
| S6 | Context is a **majority tech floor** (default ≥80% of a population unlocks a flag via `unlocks_tech`); `can_use` / `can_use_with_pack` gate world vs frontier access; personal skill still required for competence |
| S6b | `derive_tech_flags` builds context from profiles; frontier path rewards acting ahead of majority (`Allowed.frontier`) |
| S10 | `record_skill_use` / `atrophy_unused_skills` demote and drop idle skills; unused foundations can leave majority context while practiced modern skills remain |
| S7 | `era_skills::mint_with_heritage` applies optional submerged [`Heritage`] bias (affinity, rank floors, tag bias); `derive_heritage` / `simulate_lineage` build bias without cloning full skill lists |
| S8 | `vital_graph` supports continuous **ongoing effects** on the same `apply`/`tick` path as instant actions (no battle/out-of-battle mode split) |
| S9 | Content pack includes closed-world **NEO** and first post-NEO era **BRZ** (Bronze) skills/occupations plus matching context samples |
| S11 | Unassigned mint (`MintConstraints.unassigned`) yields empty skill sheet; `learn_skill` / tech-path mentors add skills when prereqs (and optional mentor) allow |
| S12 | `practice_skill` promotes ranks Basic→Intermediate→Advanced; atrophy demotes/drops idle skills |
| S13 | Occupation **career stages**: enter apprentice on core skill subset (+ optional context tech); advance to Qualified when full job package is held |
| S14 | Resource catalog + `Stockpile` / `CurrencyLedger` (default currency in pack meta); era baseline abundance hints |
| S15 | Craft recipes: `can_craft` / `craft` / `find_crafters`; common availability via context tech + recipe `common_via_tech` |
| S16 | `economy_health` and `era_transition_readiness` use **pop + occupation mix + context tech** (+ optional resource floors)—not tech alone |
| S17 | **Item class** catalog (`ItemKind`: food, drink, weapon, tool, …) with occupation links, consume effects, use-skill hints, and common-via-tech |
| S18 | **Resident / traveler** membership on Profile; community density derive counts residents by default; `mint_arrival` for unemployed PCs |
| S19 | **Passport v1** export/import (`passport_schema_version`, content_version) for portable identity handoff |
| S20 | Named community density presets `camp` / `town` / `city`; multi-community independent floors |
| S21 | Item classes carry **domain** (historical/fantasy/modern), **family** (function path), and **supersedes** for portable goods interop |
| S22 | **Animal** catalog + `balance_ecosystem` (biome tags × climate tech × hunter pressure; predators capped by prey); engagement never skill-gated (`may_engage_species`); recommended hunt skill is advisory only |
| S23 | Example **XR combat host** (`examples/xr_combat_host`): continuous (non-turn) strike resolve from weapon/armor feel bindings → pure body `Action`s; skill soft-modulates only |
| S24 | Example **desktop combat host** (`examples/desktop_combat_host`): mouse/keyboard intents map to the same `ContactReport` / `resolve_strike` path as XR |
| S25 | Example **integrated sandbox host** (`examples/kit_sandbox`): full kit packs + residency/body/ecosystem/economy + desktop combat command surface for ongoing development |
| S26 | **Skill documents** (scroll / tablet / book): inscribe when source knows skill + writer can write + materials; study relearns after atrophy; NEO has no library (camp scrolls); BRZ storehouse archive; **IRN+ libraries** |
| S27 | **NPC community defense**: score wardens/guards/hunters vs predator density pressure; resolve held/broken with density & stock deltas (host applies presentation) |
| S28 | Optional **standing + cohesion** (`SocialMode::Off` default): local access gates mentor/craft/defense/residency; multi-community residency supported; no moral alignment |
| S29 | **Governance**: per-community climates + treasuries; tax/tribute transfers; era-progressive executive seats (elder→treasury/levy/steward); NPC/PC seat-seeking for multi-settlement influence |
| S30 | **Biome economy balance**: resource `biome_tags` × baseline × richness; scaled transition floors, suggested levies/tribute, seed stocks; sandbox `balance audit` |
| S31 | **IRN (Iron Age)** reference pack: iron metallurgy, dual money (ledger + commodity + coin), literacy/library, field systems/roads, light infantry/levy; BRZ transitions to IRN |
| S32 | **World Snapshot v1**: authority dump (`world_snapshot_schema_version` + `content_version`); actors = Profile + BodyState; active community + tick/seed counters; seed@content actor key |
| S33 | **Inventory bag v1**: class stacks + provenance; actor bag + treasury bag; craft deposit; all-or-nothing transfer; snapshot actor `inventory` (v1.1); sandbox `bag` / `give` / `bag tax` |
| S34 | **Calendar v1**: `world_tick` → year/season/day; crop/hunt/campaign/forage factors; lean seasons + festivals; host-overridable `CalendarConfig` (no era-specific calendars); sandbox `date` |
| S35 | **Place graph v1**: `place_id` ≡ community; nodes (biomes, optional parent_id, spawn); edges + path cost; authority-local; sandbox `places` / `path` / `go` |
| S36 | **Contracts v1**: delivery/debt/tribute; actor+community parties; settle on fulfill; due_tick + host breach; sandbox `contract` |
| S37 | **People-conflict v1**: host-reported harm/theft/breach/insult; standing+cohesion fallout; feuds; no kit PvP damage; sandbox `conflict` |
| S38 | **§7 information/truth v1**: document quality; archive deposit/withdraw + standing gate; forge + inspect; study legibility; sandbox `forge` / `inspect` / `archive deposit` |
| S39 | **Content 0.5.1 + Snapshot extensions v1**: IRN animals; water/meat/milk foods; typed `extensions` (stocks, places, contracts, conflicts, archive, social, dens, …) |

## X — Forbidden product claims

Do **not** claim in README or crate rustdoc:

- LIGO / Virgo / GW170817 “reproduction” or multimessenger physics validation  
- Wheeler–Feynman / first-principles spacetime physics as this product’s purpose  
- EM / strong / weak / Higgs / gravitational field simulation as game vitals  
- That this is a peer-reviewed historical encyclopedia of all human occupations  

Honest discussion of renounced prior art may live in **this file** and `docs/**` only.

## Prior art (read-only)

| Archive | Role |
|---------|------|
| `C:\Projects\World-Building\era-skills-engine` | Content inspiration (occupations/skills); was entangled with bevy_godot4 |
| `C:\tstn_engine` | Graph/step salvage patterns only; physics packaging discarded |

## Preferred one-liner

> **chronicle-kit** — non-visual continuous sim core for open-world (MMO-able) games: historical identity mint, world context gates, and active/passive body effects on one timeline. Embeddable library; not a renderer and not the multiplayer service.

# chronicle-kit Standard

**Implementation:** this Rust workspace.  
**Product name for the interop surface:** *Chronicle Passport + Community Climate*.

## One-sentence claim

Games that speak chronicle-kit can share **who a person is at work in a society** and **what a place’s majority climate allows**, without sharing meshes, quests, or netcode.

## Secret sauce (do not abandon)

- Generative **local** economies (not a global tech ladder)  
- Majority-floor context from **community density** (residents by default)  
- Unemployed **arrival** PCs who earn careers locally  
- Abstract **item classes** / resources / recipes as host-brandable vocabulary  
- Continuous body timeline (no battle mode split)

## Conformance modules

| Module | Required for “compatible”? | Crates |
|--------|----------------------------|--------|
| **Core** — Passport + Community Climate | **Yes** | `era_skills`, `chronicle_join` (context/community) |
| **Economy** — stocks, craft, labor health, era readiness | Recommended | `chronicle_join` (resources/craft/labor) |
| **Ecosystem** — animal densities (biome × climate × hunters) for host PVE | Optional | `chronicle_join` (`ecosystem`) + `data/animals/` |
| **Body** — channels, apply/tick | Optional | `vital_graph` |
| **Combat feel** (host examples) | Host-side, not Core | `xr_combat_host` (VR/AR) + `desktop_combat_host` (MKB) — shared resolve |
| **Social access** (standing + cohesion) | Optional | `chronicle_join::social` — not alignment; Off = competence-only |
| **Governance / balance** | Optional | treasuries, seats, multi-climate, biome scaling |
| **World snapshot** | Recommended for multiplayer hosts | `chronicle_join::snapshot` |
| **Inventory bag** | Optional | actor + treasury item-class stacks + provenance |
| **Calendar** | Optional | civil date from tick + seasonal crop/hunt/campaign factors |
| **Place graph** | Optional | authority-local places + travel cost (`place_id` ≡ community) |
| **Contracts** | Optional | debt / delivery / tribute obligations + fulfill/breach |
| **People-conflict** | Optional | host-reported incidents, standing/cohesion fallout, feuds |
| **Information / truth (§7)** | Optional | document quality, archive access, forge/inspect |
| **Persona anchors** | Optional | generator-agnostic personality socket; host/PDS fill; kit does not interpret |
| **Eras** | Reference packs | NEO → BRZ → **IRN** (Iron Age); further eras stubbed |

## Documents

| Doc | Role |
|-----|------|
| [module-boundaries.md](./module-boundaries.md) | **Normative rings, SoR, seams, non-breaking growth** — read before new modules |
| [persona-anchors-v1.md](./persona-anchors-v1.md) | Generic persona socket + NPC spawn sequence (PDS-agnostic) |
| [positioning.md](./positioning.md) | What we standardize / refuse |
| [passport-v1.md](./passport-v1.md) | Normative identity + residency |
| [vocabulary-v1.md](./vocabulary-v1.md) | Id registry rules |
| [community-climate-v1.md](./community-climate-v1.md) | Density + local context |
| [item-classes-v1.md](./item-classes-v1.md) | Mandatory portable goods vocabulary + future domains |
| [social-access-v1.md](./social-access-v1.md) | Optional standing + cohesion (non-ideal social friction) |
| [economy-balance-v1.md](./economy-balance-v1.md) | Biome × abundance scaling for stocks, floors, levies |
| [occupation-influence-v1.md](./occupation-influence-v1.md) | Place-directed background mint prior (`resource_affinity` + weight map) |
| [world-snapshot-v1.md](./world-snapshot-v1.md) | Authority dump + actor inventory v1.1 + typed extensions v1 |
| [inventory-v1.md](./inventory-v1.md) | Portable item-class bags + provenance; actor + treasury |
| [calendar-v1.md](./calendar-v1.md) | Civil date from world_tick + seasonal sim factors |
| [place-authority-v1.md](./place-authority-v1.md) | Place ids vs server_id; spawn pool; empire same-server; tournament transfer |
| [place-graph-v1.md](./place-graph-v1.md) | Nodes, edges, path cost; optional parent_id; sandbox demo |
| [contracts-v1.md](./contracts-v1.md) | Debt / delivery / tribute; settle on fulfill; due_tick + host breach |
| [people-conflict-v1.md](./people-conflict-v1.md) | Host-reported harm/theft/breach/insult; feuds; not PvP tables |
| [information-truth-v1.md](./information-truth-v1.md) | §7 document quality, archive access, forgery resolve |
| [bridges.md](./bridges.md) | Non-normative OMI / glTF / VRM / OpenXR |

## Normative schemas

| Schema | Path |
|--------|------|
| Passport document | `data/schema/passport.schema.json` |
| Content packs | `data/schema/*.schema.json` (existing) |

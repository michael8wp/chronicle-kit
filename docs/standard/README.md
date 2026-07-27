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
| **Body** — channels, apply/tick | Optional | `vital_graph` |

## Documents

| Doc | Role |
|-----|------|
| [positioning.md](./positioning.md) | What we standardize / refuse |
| [passport-v1.md](./passport-v1.md) | Normative identity + residency |
| [vocabulary-v1.md](./vocabulary-v1.md) | Id registry rules |
| [community-climate-v1.md](./community-climate-v1.md) | Density + local context |
| [item-classes-v1.md](./item-classes-v1.md) | Mandatory portable goods vocabulary + future domains |
| [bridges.md](./bridges.md) | Non-normative OMI / glTF / VRM / OpenXR |

## Normative schemas

| Schema | Path |
|--------|------|
| Passport document | `data/schema/passport.schema.json` |
| Content packs | `data/schema/*.schema.json` (existing) |

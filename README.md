# chronicle-kit

**Non-visual rules layer** for open-world / MMO-able hosts: portable competence, **local community climate**, and generative economy math — not rendering, not accounts, not the network stack.

| | |
|--|--|
| **Status** | Active library + **interop standard surface** (Passport + Community Climate) |
| **Language** | Rust workspace |
| **Standard** | [`docs/standard/`](./docs/standard/) |
| **Host guide** | [`docs/host-integration.md`](./docs/host-integration.md) |
| **Design** | [`docs/design.md`](./docs/design.md) |
| **Claims** | [`CLAIMS.md`](./CLAIMS.md) |

## Secret sauce

Generative **local** economies: unemployed arrivals earn careers; majority tech floors come from **resident density** in a community (not a global tree); abstract item classes and craft/commission stay host-brandable.

## Interop claim

> Hosts that speak chronicle-kit can share **who a person is at work in a society** and **what a place’s majority climate allows**, without sharing meshes, quests, or netcode.

Presentation interop (glTF, VRM, OpenXR, OMI assets) stays host/industry — see [`docs/standard/bridges.md`](./docs/standard/bridges.md).

## Conformance modules

| Module | Required? | What |
|--------|-----------|------|
| **Core** | Yes | Passport (`mint_arrival`, residency), Community Climate (`derive_community_context`) |
| **Economy** | Recommended | Resources, recipes, craft, labor health, era readiness |
| **Body** | Optional | Continuous vitals (`apply` / `tick`) |
| **Ecosystem / combat hosts** | Optional | Animals + PVE densities; XR/desktop continuous combat examples |
| **Social / governance** | Optional | Standing/cohesion; treasuries; seats |
| **Snapshot / inventory / calendar / places / contracts / conflict / §7** | Optional | See [`docs/standard/`](./docs/standard/) |

Full module table: [`docs/standard/README.md`](./docs/standard/README.md).

## Crates

| Crate | Role |
|-------|------|
| `era_skills` | Content, mint (arrival/background), careers, learn/growth/atrophy, **passport export** |
| `vital_graph` | Body channels + continuous effects |
| `chronicle_join` | Spawn, context, community, economy, ecosystem, social, governance, snapshot, inventory, calendar, place, contracts, conflict, knowledge |
| `examples/kit_sandbox` | Integrated rules lab (commands for most kit APIs) |
| `examples/xr_combat_host` · `desktop_combat_host` | Continuous combat feel → body actions |

## Quick start

```bash
cd C:\Projects\chronicle-kit
cargo test --locked
cargo run -p validate_content -- data
cargo run -p economy_slice
cargo run -p mint_and_tick
```

### Player vs background

```text
mint_arrival(era, seed)              → unemployed PC
profile.enter_as_traveler(place)
profile.become_resident(place)       → counts toward density
derive_community_context(...)        → local tech floor
learn / enter_apprentice / craft …

mint_background(era, seed, job…)     → NPC economy fill
export_passport(profile)             → lobby / save handoff
```

### Density presets

`CommunityDensityConfig::camp()` · `town()` · `city()` · `named("town")`

## Host vs kit

| Kit | Host |
|-----|------|
| Skills, jobs, climate, craft rules | Art, dialogue, maps |
| Item **classes** | Item **instances** + brand skins |
| Resident / traveler | Place presentation |
| Deterministic pure functions | Authority, netcode, accounts |

## Content

Reference packs **NEO → BRZ → IRN** under `data/` (pack `content_version` in `data/pack.json`). Not the only legal vocabulary. See [`docs/standard/vocabulary-v1.md`](./docs/standard/vocabulary-v1.md).

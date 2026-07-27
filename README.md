# chronicle-kit

**Non-visual game rules layer** for continuous open-world games (including MMO-hosted): historical identity, world context, and body status math — not rendering, not accounts, not the network stack.

| | |
|--|--|
| **Status** | Active library (vertical slice + continuous effects + NEO/BRZ content) |
| **Language** | Rust workspace |
| **Design** | [`docs/design.md`](./docs/design.md) |
| **Claims** | [`CLAIMS.md`](./CLAIMS.md) |

## Product intent

```text
Host (VR / AR / mobile / desktop / dedicated server)
  visuals, input, world space, optional multiplayer netcode
        │
        ▼
chronicle-kit
  who someone is · what the world allows · active + passive body effects
  on one continuous timeline (no separate “battle mode”)
```

| This library | Host owns |
|--------------|-----------|
| Mint profiles, skills, heritage bias | Rendering, audio, UI |
| Context tech / item gates | Maps, movement, net replication |
| `apply` + `tick` (instant + ongoing effects) | Clock rate, authority, accounts |

**MMO-able / open-world:** many profiles + shared `ContextState`; pure deterministic rules for server or client.  
**Not:** an MMO product you log into, a turn-based RPG framework, or a full engine.

```text
mint(era, seed) [+ heritage] → Profile
spawn(Profile)               → BodyState + ActionAllowList
can_use(Profile, Context, …) → allow + effectiveness
apply(Action)                → instant channel changes and/or start/cancel effects
tick(n)                      → passive rates + ongoing effects (same in “fight” or not)
```

## Crates

| Crate | Role |
|-------|------|
| `era_skills` | Content pack, deterministic `mint` / `mint_with_heritage`, lineage helpers |
| `vital_graph` | Channels + continuous `apply` / `tick` + ongoing effects |
| `chronicle_join` | Spawn, food, context/`can_use`, **resources/currency**, **craft**, **labor/era readiness** |

## Build

```bash
cd C:\Projects\chronicle-kit
cargo test --locked
cargo clippy --workspace -- -D warnings
cargo fmt --check
cargo run -p validate_content -- data
```

Host integration: [`docs/host-integration.md`](./docs/host-integration.md).

### Vertical slices

```bash
cargo run -p mint_and_tick              # compare to golden
cargo run -p mint_and_tick -- --write-golden
cargo run -p economy_slice              # labor + craft + era gate demo
```

```text
mint(NEO, 42) → spawn → optional eat → TakeDamage(10) → tick(10) → golden
```

## Content (`data/`)

| Path | Role |
|------|------|
| `pack.json` | Pack-level `content_version` |
| `schema/` | JSON Schema |
| `eras/` | `NEO`, `BRZ`, … |
| `skills/` | Era skill arrays |
| `occupations/` | Era occupation arrays |
| `body_templates/` | e.g. `humanoid_default.json` |
| `foods/` | e.g. `food_grain.json` (links `item_class`) |
| `items/` | Item class catalog (food, drink, weapon, tool, …) |
| `resources/` | Stockpile resource kinds |
| `recipes/` | Craft recipes → item classes |
| `contexts/` | World context samples (tech flags + item classes) |

## Context = majority floor (Appendix B)

**Context** is what ~80% of a population already unlocks (`unlocks_tech` on skills) — **not** the most advanced players.  
**Profile** is personal skill; you can lag or **lead** (frontier).

| Path | When |
|------|------|
| Common world (`RequireContext`) | Towns/shops use majority tech |
| Frontier (`ContextOrPersonalUnlock`) | You unlock tech before context does → `Allowed.frontier` + small effectiveness bonus |

`derive_tech_flags(pack, profiles, …)` rebuilds live context; JSON under `contexts/` is offline authoring.

**Atrophy:** unused skills demote/drop (`record_skill_use` / `atrophy_unused_skills`). If ~80% forget unlocks for a tech, it **leaves context** — the world can lose foundations while still-used modern skills continue (frontier specialists).

## Dev tool (does not ship)

Optional Game Boy–style **terminal UI** to poke the sim locally:

```bash
cargo run -p chronicle_devui
```

| Feature | Notes |
|---------|--------|
| Party / seed village | Multi-agent sample for majority-floor re-derive |
| Mint | Era, seed, force occupation, heritage tilt |
| Talk | **Stub** dialogue only (host owns real dialogue forever) — reacts to job, context tech, vitals |
| Skills | `practice_skill` growth + atrophy |
| Body / actions | Continuous vitals, bleed effects, party tick |
| Check | `can_use` probes (bronze spear, frontier, …) |
| World | Load hand contexts or re-derive from party @ 80% |

**Not** a product client — authors and debugging only (`tools/chronicle_devui`). Keys: ↑↓ Enter Esc · Q quit · mint: ←→ +/− F H.

## Non-goals (this repo)

- Engine bindings / FFI package (deferred)  
- Multipass combat tables (design Appendix A; deferred)  
- Login, matchmaking, sockets, anti-cheat (host/MMO service)  
- Physics cosplay (see CLAIMS)  
- Mana / magic default channels (later feature pack)

## License

UNLICENSED / TBD (product choice open).

## Content tone

Hard-historical education. Neolithic (NEO) + early Bronze (BRZ) packs first; expand toward modern tech/skills/occupations. Magic folds into vitals later if needed.

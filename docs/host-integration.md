# Host integration — chronicle-kit middleware

Embed this library for **portable identity, local community climate, careers, resources/currency, craft/commission, labor health, era readiness, continuous body math**, plus optional ecosystem, social/governance, world snapshot, inventory bags, calendar, place graph, contracts, people-conflict, and knowledge/§7 documents. Hosts own art, dialogue, netcode, inventory **UI**, brand skins, and matchmaking.

**Content version:** see `data/pack.json` (reference eras **NEO → BRZ → IRN**).

---

## Portable identity vs host brand

| Travels with the PC (kit / save) | Host brand (per game) |
|----------------------------------|------------------------|
| Profile skills, ranks, practice | Meshes, VFX, audio |
| Occupation + stage | Job titles display copy |
| Community memberships (resident/traveler) | Place maps, architecture |
| Abstract item **class** ids (`bronze_spear`) | Skin, rarity UI, unique named loot |
| Default currency balances (optional) | Coin art, multi-currency fantasy |
| content_version | Pack DLC / era modules |

**Ready-Player-One-style lobby (future):** kit identity is the passport; each VR experience is a host that re-binds the same `Profile` to local communities and brand assets. Asset compatibility stays a host problem; the kit only guarantees **rules-compatible** identity and class tokens.

**Plug-and-play rule:** use kit item class / job / skill / community **ids** as the contract; replace presentation freely.

---

## Residents and travelers

Kit-tracked on `Profile`:

```text
enter_as_traveler(community_id, tick)   // present, optional UI "Traveler"
become_resident(community_id, tick)     // counts toward density / context
leave_community(community_id)
active_residency_display() → "Resident · village_x"
```

**Local context** uses density on **residents by default**:

```text
derive_community_context(pack, community_id, present, density, era, items?)
```

| Density knob | Default |
|--------------|---------|
| `min_fraction` | 0.80 |
| `min_sample_size` | 5 (empty floor if smaller) |
| `min_holders` | 1 (raise for sturdier towns) |
| `residents_only` | true |

Travelers do **not** invent a bronze civilization for a village they are only passing through.

---

## Canonical loop (local community)

```text
1. Load content packs (shared abstract ids)

2. PC: mint_arrival(era, seed)           // unemployed
   NPC: mint_background(era, seed, …)  // fill economy
   spawn → BodyState

3. Presence
   pc.enter_as_traveler("village_a", tick)
   // later: pc.become_resident("village_a", tick)
   background NPCs: become_resident when placed as townsfolk

4. Local climate (never global)
   ctx = derive_community_context(pack, "village_a", present, density, …)
   re-derive when residents learn/atrophy/leave

5. Careers into local economy
   learn / practice / enter_apprentice / advance_occupation using ctx.tech_flags

6. Economy
   stocks, craft, commission, economy_health / era_transition on **community sample**
```

---

## What the kit answers

| Question | API |
|----------|-----|
| Who is this? | `Profile` (skills, ranks, occupation, stage) |
| What is common here? | `ContextState` + `is_commonly_available` |
| Can they use X? | `can_use` / `can_use_with_pack` |
| Can they craft Y? | `can_craft` / `craft` (skills + stocks) |
| Who can make it for them? | `find_crafters` |
| What item classes exist (food/drink/weapon/tool)? | `ItemClassPack` by `ItemKind` |
| Eat/drink from catalog? | `resolve_consume(items, "grain"\|"water")` |
| Use gate for a weapon/tool? | `use_requirement_for_item` → `can_use` |
| Items for a job? | `items_for_profile_occupation` / job `typical_item_classes` |
| What resources exist? | `ResourcePack` + era baselines |
| Currency balance? | `CurrencyLedger` + pack `default_currency` |
| Healthy labor mix? | `economy_health` |
| Ready for next era? | `era_transition_readiness` (pop + jobs + tech + optional stocks) |
| Body over time? | `vital_graph` apply/tick |
| Animal dens / may engage? | `balance_ecosystem` / `may_engage_species` (**never** skill-gates engage) |
| World resume dump? | `export_world_snapshot` + `SnapshotExtensionsV1` / `pack_snapshot_extensions` |
| Portable goods stacks? | `InventoryBag` + `transfer_items` / `deposit_crafted` |
| Season / civil date? | `civil_date` / `season_factors_at` |
| Path between places? | `PlaceGraph::path_cost` |
| Debt / delivery / tribute? | `ContractBook` |
| Assault fallout / feud? | `report_incident` (host reports after combat) |
| Doc quality / forge / archive? | `inscribe_skill` / `forge_skill_document` / `inspect_document` / `deposit_document` |

Normative module list: [`docs/standard/README.md`](./standard/README.md).

---

## Ownership boundaries

| Kit | Host |
|-----|------|
| Resource **kinds** and stock math | Map nodes, respawn art |
| Default currency unit | Skin / dual currency UI |
| Craft eligibility | Unique item instance IDs / shop UI |
| Class **inventory bags** + provenance | Bag UI, weight limits presentation |
| Labor **diagnostics** | Spawning NPCs to fill gaps |
| Transition **readiness** | When to change era fiction |
| Body `Action` apply/tick only | **Combat hosts:** XR (`xr_combat_host`) or MKB (`desktop_combat_host`) → same strikes |
| Item **class ids** | Weapon/armor **feel** (mass, reach, haptics, meshes) |
| Place graph costs | Client movement, mesh, server handoff |
| Contract / feud **state** | Dialogue, courts, bounty UI |
| Full session composition | **`examples/kit_sandbox`** — reference integrated host for kit development |

---

## Save / load

Prefer **World Snapshot v1** for multiplayer authority:

- Core: actors (Profile + BodyState + inventory), `active_community_id`, clocks, `content_version`
- Multiplayer import: `AuthorityImportPolicy::RequireServerId`
- Optional typed bag: `SnapshotExtensionsV1` (stocks, places, contracts, conflicts, archive, social, dens, …)

Or serialize (serde) pieces:

- `Profile` / passport, `BodyState`
- `ContextState` (or re-derive from population)
- `Stockpile`, `CurrencyLedger`, bags, treasuries
- Pack `content_version` for migration

---

## Examples

```bash
cargo run -p mint_and_tick      # golden body slice
cargo run -p economy_slice      # labor + craft + transition demo
cargo run -p kit_sandbox        # integrated rules lab REPL
cargo run -p chronicle_devui    # optional microscope (not required)
cargo run -p validate_content -- data
```

---

## Explicit non-goals

- Full multipass combat tables (optional appendix); continuous XR/desktop path is primary host combat
- FFI / Unity packaging (after logic stable)
- Dialogue engines, netcode, order-book markets, matchmaking
- Global tech ladder / single shared world climate

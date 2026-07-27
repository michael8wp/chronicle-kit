# Host integration — chronicle-kit middleware

Embed this library for **portable identity, local community climate, careers, resources/currency, craft/commission, labor health, era readiness, and continuous body math**. Hosts own art, dialogue, netcode, inventory UI, brand items, and optional custom currency skins.

**Content version:** see `data/pack.json`.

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

---

## Ownership boundaries

| Kit | Host |
|-----|------|
| Resource **kinds** and stock math | Map nodes, respawn art |
| Default currency unit | Skin / dual currency UI |
| Craft eligibility | Item instance IDs |
| Labor **diagnostics** | Spawning NPCs to fill gaps |
| Transition **readiness** | When to change era fiction |
| No multipass combat (yet) | Combat presentation / resolve tables |

---

## Save / load

Serialize (serde) at least:

- `Profile` (includes `occupation_stage`, practice maps)
- `BodyState`
- `ContextState` (or re-derive from population)
- `Stockpile`, `CurrencyLedger`
- Pack `content_version` for migration

---

## Examples

```bash
cargo run -p mint_and_tick      # golden body slice
cargo run -p economy_slice      # labor + craft + transition demo
cargo run -p chronicle_devui    # optional microscope (not required)
cargo run -p validate_content -- data
```

---

## Explicit non-goals

- Industrial / modern content (until pre-industrial logic+content ceiling is done)
- Multipass combat resolve (Appendix A deferred)
- FFI / Unity packaging (after logic stable)
- Dialogue engines, netcode, order-book markets

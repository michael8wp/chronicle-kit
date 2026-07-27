# Host integration — chronicle-kit middleware

Embed this library for **identity, majority tech climate, career stages, resources/currency, craft/commission, labor health, era readiness, and continuous body math**. Hosts own art, dialogue, netcode, inventory UI, and optional custom currency skins.

**Content version:** see `data/pack.json` (currently `0.3.1`).

---

## Canonical loop

```text
1. Load content
   ContentPack, ItemClassPack, ResourcePack, RecipePack, BodyTemplatePack, FoodPack, ContextPack

2. Population
   mint / mint_with_heritage / unassigned mint
   spawn → BodyState

3. Time
   body.apply(Action) / body.tick(n)
   practice_skill / atrophy_unused_skills
   learn_skill / learn_from_mentor_pass

4. Climate
   derive_tech_flags(pack, population, 0.80) → ContextState.tech_flags
   is_commonly_available(context, recipes, item_class)
   can_use / can_use_with_pack

5. Careers
   enter_apprentice(pack, profile, job, &context.tech_flags)
   advance_occupation(...)
   eligible_occupations(...)

6. Economy
   Stockpile / CurrencyLedger
   can_craft / craft / find_crafters
   economy_health(pack, era, population)
   era_transition_readiness(pack, era, population, context, stocks?)
```

**Re-derive context** after population skill changes (learn, atrophy, death leave). Tech alone does not advance eras — see transition API.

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

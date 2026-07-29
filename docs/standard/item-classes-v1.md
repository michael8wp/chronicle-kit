# Item Classes v1 — mandatory vocabulary for portable goods

## Why this is the hard requirement

Cross-game travel of a **crafted weapon/tool** only works if both hosts share a **class id** (or an explicit map). Art can differ; **meaning** cannot.

```text
Game B crafts bronze_spear (class id)
  → CraftedGood / inventory claim carries class_id (+ provenance)
Game A imports claim
  → MUST resolve bronze_spear in its ItemClassPack (or refuse / family-fallback)
  → A applies A’s mesh + local combat binding
```

**Adherence to the kit item class catalog (or a declared compatible extension pack) is required for portable goods interop.** Skills/jobs alone are not enough.

## Layers

| Layer | Role | Future-proofing |
|-------|------|-----------------|
| **`id`** | Exact portable token | Never rename; add new ids |
| **`kind`** | food / drink / weapon / tool / armor / container / material / other | Keep stable; don’t invent “laser” as a kind |
| **`domain`** | `historical` \| `fantasy` \| `modern` | Load only domains a host supports |
| **`family`** | Function path e.g. `weapon.melee.polearm` | Fallback if exact id missing |
| **`era_introduced`** | Reference timeline | Content growth along eras |
| **`supersedes`** | Old ids this replaces | Migrations without breaking passports |

## Interop strength (normative preference)

1. **Exact id match** (required for full craft-provenance stories)  
2. **Supersession** (`new_id.supersedes` contains old id)  
3. **Family fallback** (weaker: “some polearm” not “that bronze spear”)  
4. **Reject** unknown class (safest for economy integrity)

## Future fantasy / modern without breaking historical

```text
domain=historical   // default NEO/BRZ/IRN packs (see open debate below)
domain=fantasy      // e.g. enchanted_blade — only fantasy hosts load
domain=modern       // e.g. steel_sword, printed_book — industrial+ hosts
```

**Open debate (not a rename yet):** whether `historical` should become something like `human` (species/lineage lens) vs staying timeline-flavored. Do not rename blindly — ids and packs already use `historical`.

- Same **kind** taxonomy everywhere.  
- New eras add ids; they don’t rewrite `bronze_spear`.  
- Fantasy must **not** reuse historical ids with different meaning.  
- Host private classes: `x_host_<vendor>_<name>` (see vocabulary-v1).

## Comprehensive ≠ infinite

A standard needs:

1. **Coverage of function families** used by jobs (every job’s `typical_item_classes` resolves).  
2. **Stable families** for weapons/tools/food/armor so late-era games can always find a peer.  
3. **Growth process** — new eras/domains add files under `data/items/`; CI closed-world validates.

It does **not** need every real-world object on day one. It needs **no holes in the graph**: jobs, recipes, contexts, and passports only reference registered classes.

## Host brand

| Kit | Host |
|-----|------|
| `bronze_spear` id + family + use_skills | Mesh, particle trail, legendary name |
| `consume` numerics for food/drink | Taste VO, UI icons |
| Provenance (future CraftedGood) | Display “forged in Village X” |

## Conformance (goods interop)

A host that claims **portable goods** support must:

1. Ship or accept a class pack covering all **core** ids it advertises.  
2. Reject or family-map unknown foreign class ids (documented policy).  
3. Never silently invent a new meaning for an existing id.  
4. Keep presentation out of the passport.

## API

```text
ItemClassPack::supports_class(id)
ItemClassPack::resolve_equivalent(id, family?)
ItemClassPack::by_domain(Historical|Fantasy|Modern)
ItemClassPack::by_family("weapon.melee.polearm")
```

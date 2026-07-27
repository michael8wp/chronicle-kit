# Content port guide (NEO seed)

## Goals

- Ship a **closed-world** skill + occupation set that validates under `cargo run -p validate_content -- data`.
- Prefer fewer complete jobs over many dangling skill names.
- Hard-historical educational tone (no magic in v0).

## Slug rule (IDs)

```text
skill_id = "skill_" + slug(display_name)
job_id   = "job_"   + slug(display_name)

slug(s):
  1. Take substring before first " (" if parenthetical present
  2. lowercase
  3. replace non [a-z0-9] runs with single underscore
  4. trim underscores
```

Examples:

| Display name | id |
|--------------|-----|
| Early Plant Cultivation | `skill_early_plant_cultivation` |
| Bone/Antler Carving | `skill_bone_antler_carving` |
| Land Steward Generalist | `job_land_steward_generalist` |

## Source archives

| Source | Use |
|--------|-----|
| `C:\Projects\World-Building\era-skills-engine\data\skills\skill-tree.json` | Prose inspiration; many `//` stubs — **do not port stubs** |
| `...\data\occupations\occupations.json` | Job names/historical text; only if all `skills` resolve |

## Seed inventory

### Skills (15)

**Food / resource**

| id | Notes |
|----|--------|
| `skill_gathering_edible_plants` | Root of plant skills |
| `skill_hunting_small_game` | Prereq for domestication |
| `skill_early_plant_cultivation` | Core NEO farming |
| `skill_animal_domestication` | Husbandry |
| `skill_root_digger` | Tubers |

**Stone / bone tools**

| id | Notes |
|----|--------|
| `skill_knapping_stone_tools` | Prereq for ground stone |
| `skill_ground_stone_tools` | Craft path |
| `skill_bone_antler_carving` | Prereq for polishing |
| `skill_bone_tool_polishing` | Craft path |

**Pottery + shelter (linked domain)** — clay and hearth are shared roots; pottery and dwelling branch from the same materials and fire practice.

| id | Notes |
|----|--------|
| `skill_clay_and_earth_working` | Shared material root (pots + daub) |
| `skill_hearth_and_fire_tending` | Shared fire root (home + open firing) |
| `skill_hand_building_pottery` | Prereq: clay |
| `skill_open_firing_pottery` | Prereq: hand-building + hearth |
| `skill_wattle_and_daub` | Prereq: clay |
| `skill_earthen_shelter_building` | Prereq: wattle/daub + hearth |

```text
skill_clay_and_earth_working ──┬── skill_hand_building_pottery ── skill_open_firing_pottery
                               │                                         ▲
                               └── skill_wattle_and_daub ── skill_earthen_shelter_building
skill_hearth_and_fire_tending ───────────────────────────────────────────┘
         (also prereq of open_firing_pottery)
```

### Occupations (8)

| id | Direct skill_ids (prereqs filled by mint closure) |
|----|--------------------------------------------------|
| `job_land_steward_generalist` | cultivation, domestication, root digger |
| `job_crop_experimenter` | cultivation |
| `job_herd_follower` | domestication |
| `job_tuber_and_root_specialist` | root digger |
| `job_plant_selector` | cultivation |
| `job_village_potter` | open-firing pottery |
| `job_shelter_builder` | earthen shelter building |
| `job_clay_hearth_generalist` | hand-building, wattle/daub, hearth |

## Port rules

1. Every occupation `skill_ids` entry must exist as a full skill record.  
2. If a prereq is needed but missing from source prose, **author a minimal complete skill** (description + progression + empty interlinks).  
3. Do **not** add jobs that need Net Fisher, Berry Harvester, etc. until those skills are fully written.  
4. Interlinks must also ⊆ skill set (validator closed-world).  
5. No `//` in JSON.

## Era occupation growth (normative content rule)

Occupation **counts grow geometrically era to era** (default factor **×2**):

| Era | Occupations (target) | Notes |
|-----|----------------------|--------|
| NEO | 8 | Closed seed |
| BRZ | 16 (= 8×2) | First post-NEO pack |
| next | 32 | When added |

Skills need not double as strictly; they must **close the world** for every job (prereqs + interlinks). Prefer role-shaped jobs over synonym spam.

## BRZ (Bronze Age) — first post-NEO pack

Skills root in NEO prereqs where historical. **20** BRZ skills, **16** occupations.

### Core metallurgy / settlement (original)

| id | Notes |
|----|--------|
| `skill_copper_smelting` | Prereq: hearth + clay |
| `skill_bronze_alloying` | Prereq: copper smelting |
| `skill_metal_casting` | Prereq: alloying |
| `skill_bronze_weapon_smithing` | Prereq: casting |
| `skill_plow_agriculture` | Prereq: cultivation + domestication |
| `skill_wheel_transport` | Prereq: domestication + ground stone |
| `skill_walled_settlement` | Prereq: earthen shelter |
| `skill_early_record_keeping` | Admin tallies / early records |

### Expansion (mines, water, cloth, trade, admin)

| id | Notes |
|----|--------|
| `skill_ore_mining` | Prereq: ground stone |
| `skill_tin_prospecting` | Prereq: ore mining |
| `skill_bronze_tool_finishing` | Prereq: casting |
| `skill_bronze_armor_fitting` | Prereq: weapon smithing |
| `skill_irrigation_canals` | Prereq: plow |
| `skill_granary_management` | Prereq: plow + records |
| `skill_loom_weaving` | Prereq: domestication + bone polish |
| `skill_chariot_driving` | Prereq: wheel transport |
| `skill_river_boat_haulage` | Prereq: ground stone + domestication |
| `skill_long_distance_trade` | Prereq: records |
| `skill_temple_administration` | Prereq: records |
| `skill_workshop_supervision` | Prereq: records + casting |

### Occupations (16)

`job_bronze_smith`, `job_copper_furnace_hand`, `job_plow_team_driver`, `job_cart_hauler`, `job_town_wall_builder`, `job_storehouse_scribe`, `job_ore_miner`, `job_tin_prospector`, `job_bronze_tool_finisher`, `job_canal_digger`, `job_granary_keeper`, `job_loom_weaver`, `job_chariot_driver`, `job_river_boatman`, `job_caravan_trader`, `job_temple_clerk`.

Context sample: `ctx_bronze_town` (majority-floor sample; live servers should re-derive).

## Validate

```bash
cargo run -p validate_content -- data
```

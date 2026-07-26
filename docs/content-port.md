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

## Seed inventory (PR3)

### Skills (9)

| id | Notes |
|----|--------|
| `skill_gathering_edible_plants` | Root of plant skills |
| `skill_hunting_small_game` | Prereq for domestication |
| `skill_early_plant_cultivation` | Core NEO farming |
| `skill_animal_domestication` | Husbandry |
| `skill_root_digger` | Tubers |
| `skill_knapping_stone_tools` | Prereq for ground stone |
| `skill_ground_stone_tools` | Craft path |
| `skill_bone_antler_carving` | Prereq for polishing |
| `skill_bone_tool_polishing` | Craft path |

### Occupations (5)

| id | Direct skill_ids (prereqs filled by mint closure later) |
|----|--------------------------------------------------------|
| `job_land_steward_generalist` | cultivation, domestication, root digger |
| `job_crop_experimenter` | cultivation |
| `job_herd_follower` | domestication |
| `job_tuber_and_root_specialist` | root digger |
| `job_plant_selector` | cultivation |

## Port rules

1. Every occupation `skill_ids` entry must exist as a full skill record.  
2. If a prereq is needed but missing from source prose, **author a minimal complete skill** (description + progression + empty interlinks).  
3. Do **not** add jobs that need Net Fisher, Berry Harvester, etc. until those skills are fully written.  
4. Interlinks must also ⊆ skill set (validator closed-world).  
5. No `//` in JSON.

## Validate

```bash
cargo run -p validate_content -- data
```

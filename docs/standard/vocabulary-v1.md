# Vocabulary v1 — id registry rules

## Core namespaces (reference pack + hosts)

| Kind | Pattern | Example |
|------|---------|---------|
| Skill | `^skill_[a-z0-9_]+$` | `skill_bronze_weapon_smithing` |
| Occupation | `^job_[a-z0-9_]+$` | `job_town_guard` |
| Resource | `^res_[a-z0-9_]+$` | `res_copper_ore` |
| Recipe | `^recipe_[a-z0-9_]+$` | `recipe_bronze_spear` |
| Currency | `^currency_[a-z0-9_]+$` | `currency_token` |
| Tech flag | free string, recommend `tech_*` | `tech_bronze` |
| Item class | `^[a-z][a-z0-9_]*$` | `bronze_spear`, `grain` |
| Community | host-defined string | `village_ashford`, `shard3_ward_7` |
| Era | `^[A-Z]{2,4}$` | `NEO`, `BRZ` |

## Extension / private ids

Hosts **must not** collide with reference pack ids when shipping portable passports intended for multi-title play.

Recommended private prefix:

```text
x_host_<vendor>_<name>
```

Example: `x_host_acme_laser_rifle` as an item class only that host understands.

Core interop consumers **may ignore** unknown `x_host_*` tokens without failing passport import of skills/jobs they do know.

## Content version

- Pack meta `content_version` is semver-like `MAJOR.MINOR.PATCH`.  
- Reference packs (NEO/BRZ) are **examples**, not the only legal vocabulary.  
- Passports carry `content_version` from mint-time pack.

## Stability

- Renaming a public id is a **breaking** content change (bump MAJOR).  
- Adding ids is MINOR.  
- Prose-only changes are PATCH.

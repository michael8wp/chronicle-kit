# Passport v1 (normative)

**Schema version:** `1`  
**JSON Schema:** `data/schema/passport.schema.json`  
**Rust type:** `era_skills::Passport` / `Profile` payload  

## Purpose

A **Chronicle Passport** is the portable document for cross-host and future lobby handoff. It carries rules identity only — never meshes or account credentials.

## Document shape

```json
{
  "passport_schema_version": 1,
  "content_version": "0.3.2",
  "profile": { /* Profile fields */ }
}
```

| Field | Required | Notes |
|-------|----------|--------|
| `passport_schema_version` | yes | Integer; breaking passport fields bump this |
| `content_version` | yes | Must match or be compatible with host content pack |
| `profile` | yes | Full living sheet (see below) |

## Profile fields (normative)

| Field | Semantics |
|-------|-----------|
| `era_id` | Content lens at mint (not global world unlock). **Open debate:** rename system-wide to `pack_id` (or dual fields) if multi-pack eras need clearer naming — not changed yet. |
| `occupation_id` | Empty string = unassigned / unemployed |
| `occupation_stage` | `unassigned` \| `apprentice` \| `qualified` |
| `skill_ids` / `skill_ranks` | Competence graph |
| `skill_last_used` / `skill_practice` | Atrophy / growth clocks |
| `tags` | Occupation tags |
| `community_memberships` | Map of community_id → membership |
| `active_community_id` | Optional current place |
| `seed` | Mint seed (determinism / provenance) |
| `content_version` | Pack version at mint |
| `provenance` | mint kind metadata |

### Membership

| Field | Semantics |
|-------|-----------|
| `status` | `traveler` (default for density exclusion) \| `resident` (counts toward floor) |
| `joined_tick` | Optional host clock |
| `resident_since_tick` | Optional host clock |

**Display (optional):** `"{Traveler|Resident} · {community_id}"` via `display_line` / `active_residency_display`.

## Player mode (conformance)

For “player character” interop:

1. Mint with **`mint_arrival`** (or equivalent unassigned).  
2. Attach community as **traveler**, then optionally **resident**.  
3. Do **not** require occupational mint for PCs.

Background NPCs may use occupational mint (`mint_background`).

## Import rules

1. Reject unknown `passport_schema_version` (unless host implements migration).  
2. Prefer exact `content_version` match; host may map versions.  
3. Unknown skill/job ids: host may strip, map, or reject — document policy.  
4. Host-private extension fields: only under reserved prefixes (see vocabulary).

## Export

`era_skills::export_passport(profile) → Passport`  
`era_skills::import_passport(passport) → Profile` (after version checks)

Round-trip must preserve skills, ranks, occupation stage, and memberships for the same schema version.

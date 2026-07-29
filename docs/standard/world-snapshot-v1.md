# World Snapshot v1 — authority-oriented dump

## Normative decisions

| Topic | Decision |
|-------|----------|
| Goal | **Authority dump** for resume (design around multiplayer first; single-player is a scale-down of the same shape, not a separate format) |
| Versioning | **`world_snapshot_schema_version: 1`** + **`content_version`** (agent choice: both required when host enforces pack match) |
| Actor key | **`profile.seed` + content_version** (`actor_key`) |
| Core payload | **Profiles + bodies + active community** (+ world_tick, era, focus, seed counters) |
| v1.1 additive | Optional **`inventory`** on each actor ([inventory-v1](./inventory-v1.md)) |
| Multiplayer import | **`authority.server_id` required** when using `AuthorityImportPolicy::RequireServerId` ([place-authority-v1](./place-authority-v1.md)) |
| Extensions v1 | Typed optional bag: stocks, ledger, places, treasuries, calendar, contracts, conflicts, archive, social, standings, cohesion, densities |
| Implement | Yes — this document |

## Document shape

```text
WorldSnapshot {
  world_snapshot_schema_version: 1,
  content_version,
  world_tick,
  era_id,
  active_community_id,
  focus,
  next_seed, next_doc,
  biome_tags?,
  actors: [{ label, is_player, profile, body, weapon?, shield?, armor?, block?, inventory? }],
  authority: { server_id?, snapshot_seq?, taken_unix_ms? },
  extensions: { ... }   // forward bag; not strict in v1
}
```

## Import rules

1. Reject `world_snapshot_schema_version ≠ 1`.  
2. If host passes `expected_content_version`, require exact match.  
3. Reject `focus` out of range when actors non-empty.  
4. **Multiplayer:** `import_world_snapshot_with(..., RequireServerId)` rejects missing/empty `authority.server_id`.  
5. **Sandbox / offline:** default `import_world_snapshot` stays **lenient** (`server_id` optional).  

`server_id` is **authority identity**, not a place key. Logical `place_id` / `active_community_id` stay separate ([place-authority-v1](./place-authority-v1.md)).

## Not in v1 core (typed extensions v1)

Actor **inventory** is on the actor row (v1.1). The following ride in **`extensions`** as [`SnapshotExtensionsV1`] (all optional):

| Field | Module |
|-------|--------|
| `stocks`, `ledger`, `currency_id` | economy |
| `places` | place graph |
| `treasuries` | governance |
| `calendar` | calendar config (tick stays core) |
| `contracts` | contracts book |
| `conflicts` | people-conflict |
| `archive` | knowledge / §7 docs |
| `social`, `standings`, `cohesion` | social access |
| `densities` | ecosystem |

`snapshot_extensions_version: 1`. Hosts may add extra JSON keys; typed parse ignores unknown objects that lack kit fields. Multi-climate maps may still be host-only until needed.

## API

```text
export_world_snapshot(...)
import_world_snapshot(snap, expected_content_version?)           // lenient
import_world_snapshot_with(snap, expected?, AuthorityImportPolicy)
load_world_snapshot_json / load_world_snapshot_json_with
pack_snapshot_extensions(...) / SnapshotExtensionsV1::from_value
actor_key(profile)
```

Schema: `data/schema/world_snapshot.schema.json`

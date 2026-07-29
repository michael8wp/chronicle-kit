# Place × authority (deployment locks)

How **place ids** relate to **server choice** when a player joins. chronicle-kit does not run matchmaking; hosts do. The kit only needs stable **place** strings and optional **authority** metadata on snapshots.

## Normative decisions

| # | Topic | Decision |
|---|--------|----------|
| 1 | Place id scope | **Logical world places** (`port_ash`), not shard-prefixed keys. Host directory maps place → current `server_id`. |
| 2 | Dual residency / empire | **Same authority only.** Multi-community standing is **in-game empire building**, not cross-server / cross-game empire. |
| 3 | Cross-server travel | **Allowed as host transfer** primarily for **events/tournaments** (see below) — not for permanent multi-server residency. |
| 4 | New player spawn | **Pool of spawn places** (host load-balances into `(server_id, place_id)`). |
| 5 | Snapshot multiplayer import | **`authority.server_id` required** via [`AuthorityImportPolicy::RequireServerId`]. Sandbox stays lenient. |

## Layer split

```text
Account / lobby     → host (login, character list)
Authority server_id → host process that may write the sim slice
place_id            → kit community_id (climate, residency, treasury, place-graph node)
```

Join is never “kit picks a server.” Join is:

```text
host placement policy
  → (server_id, place_id)
  → client connects to authority
  → kit: enter_as_traveler / become_resident(place_id)
```

## Place id rules

- **`place_id` ≡ `community_id`** for climate, residency, treasury, and [place-graph](./place-graph-v1.md) nodes.  
- Prefer **stable logical names** so places can **migrate** between processes without rewriting passports.  
- Do **not** bake live shard numbers into place ids (`s7_port_ash`) if the settlement can move.  
- Uniqueness is **per authority** (or per realm in the host directory). Two disconnected shards may both have a local demo id; production hosts should use a directory to avoid collisions when federating.

## Spawn pool

```text
SpawnPool = { place_id, … }     // e.g. spawn_hamlet, spawn_river, spawn_wood
New PC → pick open (server_id, place_id) from pool by capacity / region
       → mint_arrival → traveler on that place_id
```

Returning PC: host sticky row `(last_server_id, active_community_id)`; passport is a hint, not login DNS.

## Dual residency (empire)

```text
Same server_id
  place_a ←road→ place_b   // place graph, local travel_ticks
  passport memberships: resident@a + resident@b
  climates/treasuries: per place_id on that authority
```

**Out of scope for kit empire:** permanent dual residency across two `server_id`s. Standing/cohesion samples are **local to the authority’s present actors**.

## Cross-server travel & tournaments (guidance)

### Is it desirable?

**Yes, as a narrow host feature** — not as open-world seamless travel.

| Use case | Desirable? | Pattern |
|----------|------------|---------|
| Permanent multi-server empire | **No** (locked) | Don’t |
| Road between two home-world towns | **Same server only** | Place-graph local edge |
| Tournament / festival / arena weekend | **Yes** | Temporary transfer to **event authority** |
| Character move realm (rare) | Host product | Full passport export/import |

### Recommended tournament model

```text
1. Home authority freezes or exports participant passport + bag (+ body)
2. Event server_id accepts import (RequireServerId)
3. PC enters as traveler on event place_id (arena_bracket_3, …)
4. Event climate/sample is event-local (not home town density)
5. After event: export results → home re-import rewards; drop event memberships
```

**Do not** treat event places as permanent graph neighbors of home towns. Optional host flag on a transfer edge: `kind=event_transfer` (host-executed; kit does not open TCP).

### Why not seamless cross-server open world?

- Climate majority and economy stocks are **per-authority local**.  
- Dual-residency empire assumes one clock and one present sample.  
- Seamless cross-server walk reintroduces the problems you locked out in (2).

Tournaments **are** desirable as **instanced authority**, not as empire edges.

## Snapshot import policy

| Policy | `server_id` | Use |
|--------|-------------|-----|
| `Lenient` (default) | optional | kit_sandbox, offline |
| `RequireServerId` | **non-empty required** | multiplayer authority restore |

API: `import_world_snapshot_with` / `load_world_snapshot_json_with`.

## Place graph (implemented)

See [place-graph-v1](./place-graph-v1.md): authority-local nodes/edges, path cost, optional `parent_id` (host grouping only), `spawn` flag for pools.

## Host directory (not kit-normative)

```text
PlaceDirectoryEntry { place_id, server_id, realm_id?, open, content_version? }
SpawnPool → weighted list of place_ids (resolved via directory)
```

Kit never ships the directory service.

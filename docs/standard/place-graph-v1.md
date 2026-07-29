# Place graph v1

Authority-local map of **places** and **travel links**. Keeps place ids aligned with existing community / climate / treasury keys.

## What changed (delta)

| Before | After (v1) |
|--------|------------|
| `community_id` = free string only | Same string can be a **graph node** (`place_id`) |
| One flat `biome_tags` list on the host | Biomes stored **per place**; host caches active place biomes |
| No travel topology | **Edges** with `travel_ticks` + kind; shortest path (Dijkstra) |
| Multi-community = membership ids only | Multi-community **+ path cost** on one authority |
| No spawn list in kit | Nodes may set `spawn: true` → spawn pool listing |

**Unchanged:** climate derive, residency, treasury still key by the same string. Snapshot still carries `active_community_id` (not the full graph in v1 core). Cross-server join / empire rules stay in [place-authority-v1](./place-authority-v1.md).

## Normative decisions

| Topic | Decision |
|-------|----------|
| Identity | **`place_id` ≡ `community_id`** |
| Scope | **One graph per authority** (`server_id`) |
| Ids | **Logical** names (host directory maps place → server) |
| Edges | Travel kind + **travel_ticks**; undirected by default |
| Path | Shortest sum of ticks; kit does **not** move actors |
| `parent_id` | **Optional** host grouping only — kit never special-cases hierarchy |
| Spawn | `spawn: true` on nodes; host picks from pool on join |
| Snapshot | Graph **not** required in World Snapshot v1 core (host/extensions later) |

## Shapes

```text
PlaceNode {
  place_id,           // = community_id
  label?,
  kind,               // settlement | camp | hub | wilderness | other
  biome_tags,
  era_id?,            // optional multi-era map
  parent_id?,         // optional host group; no kit semantics
  tags?,
  spawn,              // spawn-pool member
}

PlaceEdge {
  from, to,
  kind,               // road | trail | river | sea | portal | other
  travel_ticks,
  directed,           // default false = both ways
}

PlaceGraph { places: Map, edges: [] }
PlacePath { places: [id…], total_ticks }
```

## API

```text
PlaceGraph::upsert_place / add_edge
neighbors / path / path_cost
biomes_of / spawn_pool / children_of(parent_id)
ensure_place(graph, id, biomes)   // lazy single node
PlaceGraph::sandbox_demo()        // three linked settlements
```

## Host duties

1. Own matchmaking and `server_id`.  
2. On join: pick spawn from pool (or sticky place).  
3. On travel: call `path_cost`, then advance host clock / body, set active `community_id`, refresh climate.  
4. Optionally set `parent_id` for UI regions — ignored by path and climate.

## Sandbox

```text
places | map
path <to> | path <from> <to>
go <place_id>
```

Demo graph: `sandbox_village` ↔ `port_ash` ↔ `inland_mill` (+ optional `region_sandbox` parent group).

## Out of scope (v1)

- Auto-moving profiles along edges  
- Cross-authority pathfinding  
- Full graph inside World Snapshot core  
- Hierarchy rules beyond optional `parent_id` storage  

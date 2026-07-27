//! **Place graph v1** — authority-local places and travel links.
//!
//! ## What this changes
//!
//! | Before | After |
//! |--------|--------|
//! | `community_id` was only a free string | Same string is a **place node** when registered |
//! | Biomes were a single host flat list | Biomes live **on each place** (host may still cache active) |
//! | No topology | **Edges** with travel cost between places |
//! | Multi-community = ids only | Multi-community + **path cost** on one authority |
//!
//! ## Locks
//!
//! - `place_id` ≡ `community_id` (climate / residency / treasury keys)  
//! - Graph is **authority-local** (one `server_id`'s map)  
//! - Logical place ids (not shard-prefixed)  
//! - **`parent_id` optional** — host grouping only; kit does not special-case hierarchy  
//! - Kit does **not** move actors; host calls travel / residency after consulting path cost  
//!
//! Cross-server transfer and matchmaking stay host-side
//! ([place-authority-v1](../../../docs/standard/place-authority-v1.md)).

use crate::error::JoinError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BinaryHeap, VecDeque};
use std::cmp::Ordering;

/// Coarse place kind (host may ignore or extend via tags).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum PlaceKind {
    /// Default settlement / village / town.
    #[default]
    Settlement,
    /// Temporary or small site.
    Camp,
    /// Road stop / waystation.
    Hub,
    /// Wild / resource area (still a community id if people camp there).
    Wilderness,
    /// Host-defined (use `tags` for detail).
    Other,
}

/// How two places connect for travel costing.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum PlaceEdgeKind {
    /// Land road / path.
    #[default]
    Road,
    /// Rough trail.
    Trail,
    /// River / coast link.
    River,
    /// Sea / long water.
    Sea,
    /// Host portal / special (still local authority).
    Portal,
    /// Other.
    Other,
}

/// One place on an authority's map.
///
/// `place_id` is the same string used as `community_id` elsewhere in the kit.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PlaceNode {
    /// Stable id (= community_id).
    pub place_id: String,
    /// Optional display label.
    #[serde(default)]
    pub label: Option<String>,
    /// Coarse kind.
    #[serde(default)]
    pub kind: PlaceKind,
    /// Biome tags for ecosystem / balance at this place.
    #[serde(default)]
    pub biome_tags: Vec<String>,
    /// Optional era lens override for hosts that multi-era one map.
    #[serde(default)]
    pub era_id: Option<String>,
    /// Optional host grouping (region, continent, …). **Not interpreted by kit.**
    #[serde(default)]
    pub parent_id: Option<String>,
    /// Free tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Host may mark spawn-pool members.
    #[serde(default)]
    pub spawn: bool,
}

impl PlaceNode {
    /// Settlement with biomes.
    pub fn settlement(place_id: impl Into<String>, biome_tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            place_id: place_id.into(),
            label: None,
            kind: PlaceKind::Settlement,
            biome_tags: biome_tags.into_iter().map(|s| s.into()).collect(),
            era_id: None,
            parent_id: None,
            tags: Vec::new(),
            spawn: false,
        }
    }

    /// Mark as a spawn-pool place.
    pub fn with_spawn(mut self, spawn: bool) -> Self {
        self.spawn = spawn;
        self
    }

    /// Optional parent grouping.
    pub fn with_parent(mut self, parent_id: impl Into<String>) -> Self {
        self.parent_id = Some(parent_id.into());
        self
    }

    /// Display label.
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Undirected travel link (stored once; traversal is both ways unless `directed`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlaceEdge {
    /// Endpoint A.
    pub from: String,
    /// Endpoint B.
    pub to: String,
    /// Travel kind.
    #[serde(default)]
    pub kind: PlaceEdgeKind,
    /// Cost in host ticks (≥ 0). 0 = free/instant local hop.
    pub travel_ticks: u64,
    /// If true, only `from → to` (rare). Default undirected.
    #[serde(default)]
    pub directed: bool,
}

impl PlaceEdge {
    /// Undirected road with cost.
    pub fn road(from: impl Into<String>, to: impl Into<String>, travel_ticks: u64) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            kind: PlaceEdgeKind::Road,
            travel_ticks,
            directed: false,
        }
    }

    /// Undirected trail.
    pub fn trail(from: impl Into<String>, to: impl Into<String>, travel_ticks: u64) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            kind: PlaceEdgeKind::Trail,
            travel_ticks,
            directed: false,
        }
    }
}

/// Shortest-path result (Dijkstra on travel_ticks).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlacePath {
    /// Place ids from origin to destination (inclusive).
    pub places: Vec<String>,
    /// Total travel_ticks along the path.
    pub total_ticks: u64,
}

/// Authority-local place map.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PlaceGraph {
    /// Nodes by place_id.
    #[serde(default)]
    pub places: BTreeMap<String, PlaceNode>,
    /// Edges (may include both directions as separate rows if directed).
    #[serde(default)]
    pub edges: Vec<PlaceEdge>,
}

impl PlaceGraph {
    /// Empty graph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or replace a place.
    pub fn upsert_place(&mut self, node: PlaceNode) {
        self.places.insert(node.place_id.clone(), node);
    }

    /// Add an edge. Endpoints should exist (not required, but path will fail if missing).
    pub fn add_edge(&mut self, edge: PlaceEdge) {
        self.edges.push(edge);
    }

    /// Get place or error.
    pub fn require(&self, place_id: &str) -> Result<&PlaceNode, JoinError> {
        self.places
            .get(place_id)
            .ok_or_else(|| JoinError::Other(format!("unknown place `{place_id}`")))
    }

    /// Biome tags for a place (empty if unknown).
    pub fn biomes_of(&self, place_id: &str) -> &[String] {
        self.places
            .get(place_id)
            .map(|p| p.biome_tags.as_slice())
            .unwrap_or(&[])
    }

    /// Place ids marked `spawn: true` (spawn pool).
    pub fn spawn_pool(&self) -> Vec<String> {
        self.places
            .values()
            .filter(|p| p.spawn)
            .map(|p| p.place_id.clone())
            .collect()
    }

    /// Children by optional `parent_id` (host grouping; no semantics beyond filter).
    pub fn children_of(&self, parent_id: &str) -> Vec<&PlaceNode> {
        self.places
            .values()
            .filter(|p| p.parent_id.as_deref() == Some(parent_id))
            .collect()
    }

    /// Neighbor place_ids and edge cost from `place_id`.
    pub fn neighbors(&self, place_id: &str) -> Vec<(String, u64, PlaceEdgeKind)> {
        let mut out = Vec::new();
        for e in &self.edges {
            if e.from == place_id {
                out.push((e.to.clone(), e.travel_ticks, e.kind));
            } else if !e.directed && e.to == place_id {
                out.push((e.from.clone(), e.travel_ticks, e.kind));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Shortest path by sum of `travel_ticks` (Dijkstra). `None` if unreachable.
    pub fn path(&self, from: &str, to: &str) -> Option<PlacePath> {
        if from == to {
            if self.places.contains_key(from) {
                return Some(PlacePath {
                    places: vec![from.into()],
                    total_ticks: 0,
                });
            }
            return None;
        }
        if !self.places.contains_key(from) || !self.places.contains_key(to) {
            return None;
        }

        #[derive(Eq, PartialEq)]
        struct State {
            cost: u64,
            place: String,
        }
        impl Ord for State {
            fn cmp(&self, other: &Self) -> Ordering {
                other
                    .cost
                    .cmp(&self.cost)
                    .then_with(|| self.place.cmp(&other.place))
            }
        }
        impl PartialOrd for State {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        let mut dist: BTreeMap<String, u64> = BTreeMap::new();
        let mut prev: BTreeMap<String, String> = BTreeMap::new();
        let mut heap = BinaryHeap::new();
        dist.insert(from.into(), 0);
        heap.push(State {
            cost: 0,
            place: from.into(),
        });

        while let Some(State { cost, place }) = heap.pop() {
            if place == to {
                break;
            }
            if dist.get(&place).copied().unwrap_or(u64::MAX) < cost {
                continue;
            }
            for (next, edge_cost, _) in self.neighbors(&place) {
                let ncost = cost.saturating_add(edge_cost);
                if ncost < dist.get(&next).copied().unwrap_or(u64::MAX) {
                    dist.insert(next.clone(), ncost);
                    prev.insert(next.clone(), place.clone());
                    heap.push(State {
                        cost: ncost,
                        place: next,
                    });
                }
            }
        }

        let total = *dist.get(to)?;
        let mut places = VecDeque::new();
        let mut cur = to.to_string();
        places.push_front(cur.clone());
        while let Some(p) = prev.get(&cur) {
            places.push_front(p.clone());
            cur = p.clone();
            if cur == from {
                break;
            }
        }
        if places.front().map(|s| s.as_str()) != Some(from) {
            return None;
        }
        Some(PlacePath {
            places: places.into_iter().collect(),
            total_ticks: total,
        })
    }

    /// Path cost or error if unreachable / unknown.
    pub fn path_cost(&self, from: &str, to: &str) -> Result<PlacePath, JoinError> {
        self.path(from, to).ok_or_else(|| {
            JoinError::Other(format!("no path from `{from}` to `{to}`"))
        })
    }

    /// All place ids sorted.
    pub fn place_ids(&self) -> Vec<String> {
        self.places.keys().cloned().collect()
    }

    /// Human-readable summary lines.
    pub fn summary_lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "places={} edges={}",
            self.places.len(),
            self.edges.len()
        )];
        for p in self.places.values() {
            let parent = p
                .parent_id
                .as_ref()
                .map(|x| format!(" parent={x}"))
                .unwrap_or_default();
            let spawn = if p.spawn { " spawn" } else { "" };
            lines.push(format!(
                "  {} [{:?}] biomes={:?}{parent}{spawn}",
                p.place_id, p.kind, p.biome_tags
            ));
        }
        for e in &self.edges {
            let link = if e.directed { "->" } else { "<->" };
            lines.push(format!(
                "  {} {} {} {:?} {}t",
                e.from, link, e.to, e.kind, e.travel_ticks
            ));
        }
        lines
    }

    /// Small multi-place demo graph for sandboxes (two spawn villages + inland).
    pub fn sandbox_demo() -> Self {
        let mut g = Self::new();
        g.upsert_place(
            PlaceNode::settlement(
                "sandbox_village",
                ["woodland".to_string(), "grassy_plain".to_string()],
            )
            .with_label("Sandbox Village")
            .with_spawn(true),
        );
        g.upsert_place(
            PlaceNode::settlement("port_ash", ["river_valley".to_string(), "grassy_plain".to_string()])
                .with_label("Port Ash")
                .with_spawn(true),
        );
        g.upsert_place(
            PlaceNode::settlement("inland_mill", ["woodland".to_string()])
                .with_label("Inland Mill"),
        );
        // Optional host grouping example (ignored by path/climate):
        g.upsert_place(
            PlaceNode {
                place_id: "region_sandbox".into(),
                label: Some("Sandbox region (group only)".into()),
                kind: PlaceKind::Other,
                biome_tags: vec![],
                era_id: None,
                parent_id: None,
                tags: vec!["region".into()],
                spawn: false,
            },
        );
        if let Some(p) = g.places.get_mut("sandbox_village") {
            p.parent_id = Some("region_sandbox".into());
        }
        if let Some(p) = g.places.get_mut("port_ash") {
            p.parent_id = Some("region_sandbox".into());
        }
        if let Some(p) = g.places.get_mut("inland_mill") {
            p.parent_id = Some("region_sandbox".into());
        }
        g.add_edge(PlaceEdge::road("sandbox_village", "port_ash", 40));
        g.add_edge(PlaceEdge::trail("port_ash", "inland_mill", 25));
        g.add_edge(PlaceEdge::road("sandbox_village", "inland_mill", 55));
        g
    }
}

/// Ensure a place exists when host only has a community id (lazy single-node graph).
pub fn ensure_place(
    graph: &mut PlaceGraph,
    place_id: &str,
    biome_tags: &[String],
) {
    if !graph.places.contains_key(place_id) {
        graph.upsert_place(PlaceNode::settlement(place_id, biome_tags.iter().cloned()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_picks_shorter_route() {
        let g = PlaceGraph::sandbox_demo();
        // direct sandbox→inland 55 vs via port 40+25=65 → prefer direct
        let p = g.path_cost("sandbox_village", "inland_mill").unwrap();
        assert_eq!(p.total_ticks, 55);
        assert_eq!(p.places, vec!["sandbox_village", "inland_mill"]);
        let p2 = g.path_cost("sandbox_village", "port_ash").unwrap();
        assert_eq!(p2.total_ticks, 40);
    }

    #[test]
    fn unknown_place_errors() {
        let g = PlaceGraph::sandbox_demo();
        assert!(g.path_cost("sandbox_village", "nope").is_err());
    }

    #[test]
    fn spawn_pool_and_parent() {
        let g = PlaceGraph::sandbox_demo();
        let pool = g.spawn_pool();
        assert!(pool.iter().any(|p| p == "sandbox_village"));
        assert!(pool.iter().any(|p| p == "port_ash"));
        assert!(!pool.iter().any(|p| p == "inland_mill"));
        let kids = g.children_of("region_sandbox");
        assert_eq!(kids.len(), 3);
    }

    #[test]
    fn biomes_on_node() {
        let g = PlaceGraph::sandbox_demo();
        assert!(g.biomes_of("port_ash").iter().any(|b| b == "river_valley"));
    }
}

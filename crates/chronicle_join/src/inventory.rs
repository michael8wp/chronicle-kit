//! **Inventory bag v1** — portable stacks of item classes with provenance.
//!
//! ## Interview locks
//!
//! - Portable **instance bag** (not shop UI)  
//! - Line = **class_id + qty + provenance**  
//! - Owners: **actor bag** + **community treasury bag**  
//! - Stack by **class_id only** (same class merges; first provenance kept)  
//! - Transfer **all-or-nothing** quantity  
//! - Snapshot: bags on actors (v1.1 additive field)
//!
//! Distinct from [`crate::resources::Stockpile`] (`res_*` bulk). Bags hold
//! **item class** tokens (`iron_spear`, `grain`, …).

use crate::error::JoinError;
use crate::governance::CommunityTreasury;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How an inventory line was obtained (host may extend via tags).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceKind {
    /// Unknown / migrated.
    #[default]
    Unknown,
    /// Output of a craft recipe.
    Crafted,
    /// Harvest / loot / hunt.
    Loot,
    /// Tax or levy into public stores.
    Tax,
    /// Tribute between treasuries.
    Tribute,
    /// Gift or trade (host).
    Transfer,
    /// Market purchase (host).
    Purchase,
}

/// Provenance attached to a stack (not unique-item identity).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct InventoryProvenance {
    /// Origin kind.
    #[serde(default)]
    pub kind: ProvenanceKind,
    /// Optional source label (crafter seed, animal id, recipe id).
    #[serde(default)]
    pub source: Option<String>,
    /// Community where created or last taxed.
    #[serde(default)]
    pub community_id: Option<String>,
    /// Host tick when created/updated.
    #[serde(default)]
    pub tick: Option<u64>,
}

impl InventoryProvenance {
    /// Crafted at tick in community.
    pub fn crafted(source: impl Into<String>, community_id: impl Into<String>, tick: u64) -> Self {
        Self {
            kind: ProvenanceKind::Crafted,
            source: Some(source.into()),
            community_id: Some(community_id.into()),
            tick: Some(tick),
        }
    }

    /// Loot / harvest.
    pub fn loot(source: impl Into<String>, tick: u64) -> Self {
        Self {
            kind: ProvenanceKind::Loot,
            source: Some(source.into()),
            community_id: None,
            tick: Some(tick),
        }
    }

    /// Tax into treasury.
    pub fn tax(community_id: impl Into<String>, tick: u64) -> Self {
        Self {
            kind: ProvenanceKind::Tax,
            source: None,
            community_id: Some(community_id.into()),
            tick: Some(tick),
        }
    }
}

/// One stack line (merged by `item_class_id`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InventoryLine {
    /// Kit item class id.
    pub item_class_id: String,
    /// Count (≥ 1 when present in bag).
    pub qty: u64,
    /// Provenance of the stack (kept from first add when merging).
    #[serde(default)]
    pub provenance: InventoryProvenance,
}

/// Portable bag of item-class stacks.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct InventoryBag {
    /// Stacks keyed by item_class_id.
    #[serde(default)]
    pub lines: BTreeMap<String, InventoryLine>,
}

impl InventoryBag {
    /// Empty bag.
    pub fn new() -> Self {
        Self::default()
    }

    /// Quantity of a class (0 if missing).
    pub fn qty(&self, item_class_id: &str) -> u64 {
        self.lines.get(item_class_id).map(|l| l.qty).unwrap_or(0)
    }

    /// True if empty.
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Number of distinct classes.
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Iterate lines (id order).
    pub fn iter(&self) -> impl Iterator<Item = &InventoryLine> {
        self.lines.values()
    }

    /// Add quantity; merges into existing stack by class_id.
    ///
    /// On merge, **existing provenance is kept** (first-write wins).
    pub fn add(
        &mut self,
        item_class_id: impl Into<String>,
        qty: u64,
        provenance: InventoryProvenance,
    ) {
        if qty == 0 {
            return;
        }
        let id = item_class_id.into();
        self.lines
            .entry(id.clone())
            .and_modify(|l| l.qty = l.qty.saturating_add(qty))
            .or_insert(InventoryLine {
                item_class_id: id,
                qty,
                provenance,
            });
    }

    /// Remove quantity; all-or-nothing. Removes line if qty hits 0.
    pub fn try_remove(&mut self, item_class_id: &str, qty: u64) -> Result<(), JoinError> {
        if qty == 0 {
            return Ok(());
        }
        let have = self.qty(item_class_id);
        if have < qty {
            return Err(JoinError::Other(format!(
                "insufficient item `{item_class_id}`: need {qty}, have {have}"
            )));
        }
        let left = have - qty;
        if left == 0 {
            self.lines.remove(item_class_id);
        } else if let Some(l) = self.lines.get_mut(item_class_id) {
            l.qty = left;
        }
        Ok(())
    }

    /// Whether bag can afford all entries.
    pub fn can_afford(&self, need: &BTreeMap<String, u64>) -> bool {
        need.iter().all(|(id, n)| self.qty(id) >= *n)
    }

    /// Atomic remove of many classes.
    pub fn try_remove_all(&mut self, need: &BTreeMap<String, u64>) -> Result<(), JoinError> {
        if !self.can_afford(need) {
            for (id, n) in need {
                let have = self.qty(id);
                if have < *n {
                    return Err(JoinError::Other(format!(
                        "insufficient item `{id}`: need {n}, have {have}"
                    )));
                }
            }
        }
        for (id, n) in need {
            self.try_remove(id, *n)?;
        }
        Ok(())
    }
}

/// Transfer `qty` of `item_class_id` from one bag to another (all-or-nothing).
///
/// Destination stack keeps its provenance if already present; else copies source line provenance.
pub fn transfer_items(
    from: &mut InventoryBag,
    to: &mut InventoryBag,
    item_class_id: &str,
    qty: u64,
) -> Result<(), JoinError> {
    if qty == 0 {
        return Ok(());
    }
    let prov = from
        .lines
        .get(item_class_id)
        .map(|l| l.provenance.clone())
        .unwrap_or_default();
    from.try_remove(item_class_id, qty)?;
    if to.lines.contains_key(item_class_id) {
        to.add(item_class_id, qty, InventoryProvenance::default());
    } else {
        to.add(item_class_id, qty, prov);
    }
    Ok(())
}

/// Transfer many classes (atomic).
pub fn transfer_items_all(
    from: &mut InventoryBag,
    to: &mut InventoryBag,
    amounts: &BTreeMap<String, u64>,
) -> Result<(), JoinError> {
    if !from.can_afford(amounts) {
        return from.try_remove_all(amounts); // produces clear error
    }
    for (id, n) in amounts {
        transfer_items(from, to, id, *n)?;
    }
    Ok(())
}

/// Levy items from a person bag into a treasury bag (tax fiction).
pub fn levy_items(
    person: &mut InventoryBag,
    treasury: &mut CommunityTreasury,
    amounts: &BTreeMap<String, u64>,
    community_id: &str,
    tick: u64,
) -> Result<(), JoinError> {
    person.try_remove_all(amounts)?;
    for (id, n) in amounts {
        treasury.bag.add(
            id,
            *n,
            InventoryProvenance::tax(community_id, tick),
        );
    }
    Ok(())
}

/// Tribute: move items treasury A → B.
pub fn tribute_items(
    from: &mut CommunityTreasury,
    to: &mut CommunityTreasury,
    amounts: &BTreeMap<String, u64>,
) -> Result<(), JoinError> {
    transfer_items_all(&mut from.bag, &mut to.bag, amounts)
}

/// Deposit craft output into a bag.
pub fn deposit_crafted(
    bag: &mut InventoryBag,
    item_class_id: impl Into<String>,
    qty: u64,
    recipe_id: impl Into<String>,
    community_id: impl Into<String>,
    tick: u64,
) {
    bag.add(
        item_class_id,
        qty,
        InventoryProvenance::crafted(recipe_id, community_id, tick),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_same_class_keeps_first_provenance() {
        let mut bag = InventoryBag::new();
        bag.add(
            "iron_spear",
            1,
            InventoryProvenance::crafted("recipe_a", "town", 1),
        );
        bag.add(
            "iron_spear",
            2,
            InventoryProvenance::loot("wolf", 2),
        );
        assert_eq!(bag.qty("iron_spear"), 3);
        assert_eq!(
            bag.lines["iron_spear"].provenance.kind,
            ProvenanceKind::Crafted
        );
    }

    #[test]
    fn transfer_all_or_nothing() {
        let mut a = InventoryBag::new();
        let mut b = InventoryBag::new();
        a.add("grain", 5, InventoryProvenance::default());
        assert!(transfer_items(&mut a, &mut b, "grain", 6).is_err());
        assert_eq!(a.qty("grain"), 5);
        transfer_items(&mut a, &mut b, "grain", 3).unwrap();
        assert_eq!(a.qty("grain"), 2);
        assert_eq!(b.qty("grain"), 3);
    }

    #[test]
    fn levy_to_treasury_bag() {
        let mut person = InventoryBag::new();
        person.add("grain", 10, InventoryProvenance::default());
        let mut t = CommunityTreasury::new("c1");
        let mut amt = BTreeMap::new();
        amt.insert("grain".into(), 4);
        levy_items(&mut person, &mut t, &amt, "c1", 9).unwrap();
        assert_eq!(person.qty("grain"), 6);
        assert_eq!(t.bag.qty("grain"), 4);
        assert_eq!(t.bag.lines["grain"].provenance.kind, ProvenanceKind::Tax);
    }
}

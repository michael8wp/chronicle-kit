//! **Contracts v1** — obligations + settlement (not law/quest UI).
//!
//! ## Interview locks
//!
//! - Model: **open → fulfilled | breached | cancelled** with terms  
//! - Parties: **actor** (`subject_id`) or **community** (`place_id` / treasury)  
//! - Settlement: **on fulfill** (no escrow vault in v1)  
//! - Time: **`due_tick`** + `is_overdue`; host calls **breach** (no auto-crime)  
//! - Kinds: **delivery**, **debt**, **tribute**  
//!
//! Distinct from instant tax/tribute transfers and from `find_crafters` (match only).

use crate::error::JoinError;
use crate::inventory::{transfer_items, InventoryBag};
use crate::resources::{CurrencyLedger, Stockpile};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Who is on a side of a contract.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PartyKind {
    /// Living person (`subject_id`, typically `seed:N`).
    Actor,
    /// Place / community treasury (`place_id` ≡ community_id).
    Community,
}

/// One party.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ContractParty {
    /// Actor vs community.
    pub kind: PartyKind,
    /// `subject_id` or `place_id`.
    pub id: String,
}

impl ContractParty {
    /// Actor party.
    pub fn actor(subject_id: impl Into<String>) -> Self {
        Self {
            kind: PartyKind::Actor,
            id: subject_id.into(),
        }
    }

    /// Community / treasury party.
    pub fn community(place_id: impl Into<String>) -> Self {
        Self {
            kind: PartyKind::Community,
            id: place_id.into(),
        }
    }
}

/// Contract purpose (v1 set).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ContractKind {
    /// Deliver goods (craft commission, barter delivery).
    Delivery,
    /// Repay currency and/or resources (loan).
    Debt,
    /// Scheduled or one-shot public transfer (person→treasury or treasury→treasury).
    Tribute,
}

/// Lifecycle.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum ContractState {
    /// Active obligation.
    #[default]
    Open,
    /// Terms settled successfully.
    Fulfilled,
    /// Host declared breach (overdue or repudiation).
    Breached,
    /// Mutual or host cancel without fulfill.
    Cancelled,
}

/// One transferable obligation line (obligor → obligee on settle).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContractTerm {
    /// Currency minor units.
    Currency {
        /// Currency id.
        currency_id: String,
        /// Amount.
        amount: u64,
    },
    /// Stockpile resource.
    Resource {
        /// `res_*` id.
        resource_id: String,
        /// Amount.
        amount: u64,
    },
    /// Inventory item class stack.
    Item {
        /// Item class id.
        item_class_id: String,
        /// Quantity.
        qty: u64,
    },
}

impl ContractTerm {
    /// Currency term.
    pub fn currency(currency_id: impl Into<String>, amount: u64) -> Self {
        Self::Currency {
            currency_id: currency_id.into(),
            amount,
        }
    }

    /// Resource term.
    pub fn resource(resource_id: impl Into<String>, amount: u64) -> Self {
        Self::Resource {
            resource_id: resource_id.into(),
            amount,
        }
    }

    /// Item term.
    pub fn item(item_class_id: impl Into<String>, qty: u64) -> Self {
        Self::Item {
            item_class_id: item_class_id.into(),
            qty,
        }
    }
}

/// One contract document.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Contract {
    /// Stable id (`c1`, …).
    pub id: String,
    /// Kind.
    pub kind: ContractKind,
    /// Lifecycle state.
    pub state: ContractState,
    /// Who owes the terms.
    pub obligor: ContractParty,
    /// Who is owed.
    pub obligee: ContractParty,
    /// What moves on fulfill (obligor → obligee).
    pub terms: Vec<ContractTerm>,
    /// Opened at world tick.
    pub opened_tick: u64,
    /// Optional due tick (inclusive deadline: overdue when `tick > due_tick`).
    #[serde(default)]
    pub due_tick: Option<u64>,
    /// Optional place jurisdiction (where opened).
    #[serde(default)]
    pub place_id: Option<String>,
    /// Optional craft recipe hint (delivery / commission).
    #[serde(default)]
    pub recipe_id: Option<String>,
    /// Free tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Tick when closed (fulfill/breach/cancel).
    #[serde(default)]
    pub closed_tick: Option<u64>,
}

impl Contract {
    /// Whether still open.
    pub fn is_open(&self) -> bool {
        self.state == ContractState::Open
    }

    /// Overdue if open and `current_tick > due_tick`.
    pub fn is_overdue(&self, current_tick: u64) -> bool {
        self.is_open()
            && self
                .due_tick
                .map(|d| current_tick > d)
                .unwrap_or(false)
    }
}

/// Mutable assets for one party at settle time (host binds actor or treasury).
#[derive(Debug)]
pub struct PartyAssets<'a> {
    /// Resource stocks.
    pub stocks: Option<&'a mut Stockpile>,
    /// Item bag.
    pub bag: Option<&'a mut InventoryBag>,
    /// Currency.
    pub ledger: Option<&'a mut CurrencyLedger>,
}

impl PartyAssets<'_> {
    /// Empty view.
    pub fn empty() -> PartyAssets<'static> {
        PartyAssets {
            stocks: None,
            bag: None,
            ledger: None,
        }
    }
}

/// Whether obligor can cover all terms.
pub fn can_afford_terms(assets: &PartyAssets<'_>, terms: &[ContractTerm]) -> bool {
    for t in terms {
        match t {
            ContractTerm::Currency { currency_id, amount } => {
                let have = assets.ledger.as_ref().map(|l| l.get(currency_id)).unwrap_or(0);
                if have < *amount {
                    return false;
                }
            }
            ContractTerm::Resource { resource_id, amount } => {
                let have = assets.stocks.as_ref().map(|s| s.get(resource_id)).unwrap_or(0);
                if have < *amount {
                    return false;
                }
            }
            ContractTerm::Item { item_class_id, qty } => {
                let have = assets.bag.as_ref().map(|b| b.qty(item_class_id)).unwrap_or(0);
                if have < *qty {
                    return false;
                }
            }
        }
    }
    true
}

/// Transfer all terms obligor → obligee (all-or-nothing check first).
pub fn transfer_terms(
    from: &mut PartyAssets<'_>,
    to: &mut PartyAssets<'_>,
    terms: &[ContractTerm],
) -> Result<(), JoinError> {
    if !can_afford_terms(from, terms) {
        return Err(JoinError::Other(
            "obligor cannot afford contract terms".into(),
        ));
    }
    for t in terms {
        match t {
            ContractTerm::Currency { currency_id, amount } => {
                let fl = from
                    .ledger
                    .as_mut()
                    .ok_or_else(|| JoinError::Other("obligor has no currency ledger".into()))?;
                let tl = to
                    .ledger
                    .as_mut()
                    .ok_or_else(|| JoinError::Other("obligee has no currency ledger".into()))?;
                fl.try_debit(currency_id, *amount)?;
                tl.credit(currency_id, *amount);
            }
            ContractTerm::Resource { resource_id, amount } => {
                let fs = from
                    .stocks
                    .as_mut()
                    .ok_or_else(|| JoinError::Other("obligor has no stocks".into()))?;
                let ts = to
                    .stocks
                    .as_mut()
                    .ok_or_else(|| JoinError::Other("obligee has no stocks".into()))?;
                fs.try_spend(resource_id, *amount)?;
                ts.add(resource_id, *amount);
            }
            ContractTerm::Item { item_class_id, qty } => {
                let fb = from
                    .bag
                    .as_mut()
                    .ok_or_else(|| JoinError::Other("obligor has no bag".into()))?;
                let tb = to
                    .bag
                    .as_mut()
                    .ok_or_else(|| JoinError::Other("obligee has no bag".into()))?;
                transfer_items(fb, tb, item_class_id, *qty)?;
            }
        }
    }
    Ok(())
}

/// Registry of contracts on an authority.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ContractBook {
    /// By contract id.
    #[serde(default)]
    pub by_id: BTreeMap<String, Contract>,
    /// Next id counter.
    #[serde(default)]
    pub next_id: u64,
}

impl ContractBook {
    /// Empty book.
    pub fn new() -> Self {
        Self::default()
    }

    fn alloc_id(&mut self) -> String {
        self.next_id = self.next_id.saturating_add(1);
        format!("c{}", self.next_id)
    }

    /// Open a contract (state Open).
    pub fn open(
        &mut self,
        kind: ContractKind,
        obligor: ContractParty,
        obligee: ContractParty,
        terms: Vec<ContractTerm>,
        opened_tick: u64,
        due_tick: Option<u64>,
        place_id: Option<String>,
        recipe_id: Option<String>,
    ) -> Result<Contract, JoinError> {
        if terms.is_empty() {
            return Err(JoinError::Other("contract needs at least one term".into()));
        }
        if obligor == obligee {
            return Err(JoinError::Other("obligor and obligee must differ".into()));
        }
        let id = self.alloc_id();
        let c = Contract {
            id: id.clone(),
            kind,
            state: ContractState::Open,
            obligor,
            obligee,
            terms,
            opened_tick,
            due_tick,
            place_id,
            recipe_id,
            tags: Vec::new(),
            closed_tick: None,
        };
        self.by_id.insert(id, c.clone());
        Ok(c)
    }

    /// Delivery / commission helper.
    pub fn open_delivery(
        &mut self,
        obligor: ContractParty,
        obligee: ContractParty,
        terms: Vec<ContractTerm>,
        opened_tick: u64,
        due_tick: Option<u64>,
        place_id: Option<String>,
        recipe_id: Option<String>,
    ) -> Result<Contract, JoinError> {
        self.open(
            ContractKind::Delivery,
            obligor,
            obligee,
            terms,
            opened_tick,
            due_tick,
            place_id,
            recipe_id,
        )
    }

    /// Debt helper.
    pub fn open_debt(
        &mut self,
        obligor: ContractParty,
        obligee: ContractParty,
        terms: Vec<ContractTerm>,
        opened_tick: u64,
        due_tick: Option<u64>,
        place_id: Option<String>,
    ) -> Result<Contract, JoinError> {
        self.open(
            ContractKind::Debt,
            obligor,
            obligee,
            terms,
            opened_tick,
            due_tick,
            place_id,
            None,
        )
    }

    /// Tribute helper.
    pub fn open_tribute(
        &mut self,
        obligor: ContractParty,
        obligee: ContractParty,
        terms: Vec<ContractTerm>,
        opened_tick: u64,
        due_tick: Option<u64>,
        place_id: Option<String>,
    ) -> Result<Contract, JoinError> {
        self.open(
            ContractKind::Tribute,
            obligor,
            obligee,
            terms,
            opened_tick,
            due_tick,
            place_id,
            None,
        )
    }

    /// Get mut contract.
    pub fn get_mut(&mut self, id: &str) -> Result<&mut Contract, JoinError> {
        self.by_id
            .get_mut(id)
            .ok_or_else(|| JoinError::Other(format!("unknown contract `{id}`")))
    }

    /// Get contract.
    pub fn get(&self, id: &str) -> Result<&Contract, JoinError> {
        self.by_id
            .get(id)
            .ok_or_else(|| JoinError::Other(format!("unknown contract `{id}`")))
    }

    /// Transfer terms then mark fulfilled.
    pub fn fulfill(
        &mut self,
        id: &str,
        at_tick: u64,
        obligor_assets: &mut PartyAssets<'_>,
        obligee_assets: &mut PartyAssets<'_>,
    ) -> Result<&Contract, JoinError> {
        let terms = {
            let c = self.get(id)?;
            if !c.is_open() {
                return Err(JoinError::Other(format!(
                    "contract `{id}` is not open ({:?})",
                    c.state
                )));
            }
            c.terms.clone()
        };
        transfer_terms(obligor_assets, obligee_assets, &terms)?;
        let c = self.get_mut(id)?;
        c.state = ContractState::Fulfilled;
        c.closed_tick = Some(at_tick);
        Ok(self.get(id)?)
    }

    /// Mark fulfilled without moving assets (host already settled).
    pub fn mark_fulfilled(&mut self, id: &str, at_tick: u64) -> Result<&Contract, JoinError> {
        let c = self.get_mut(id)?;
        if !c.is_open() {
            return Err(JoinError::Other(format!(
                "contract `{id}` is not open ({:?})",
                c.state
            )));
        }
        c.state = ContractState::Fulfilled;
        c.closed_tick = Some(at_tick);
        Ok(self.get(id)?)
    }

    /// Host-declared breach (optionally after `is_overdue`).
    pub fn breach(&mut self, id: &str, at_tick: u64) -> Result<&Contract, JoinError> {
        let c = self.get_mut(id)?;
        if !c.is_open() {
            return Err(JoinError::Other(format!(
                "contract `{id}` is not open ({:?})",
                c.state
            )));
        }
        c.state = ContractState::Breached;
        c.closed_tick = Some(at_tick);
        Ok(self.get(id)?)
    }

    /// Cancel without fulfill.
    pub fn cancel(&mut self, id: &str, at_tick: u64) -> Result<&Contract, JoinError> {
        let c = self.get_mut(id)?;
        if !c.is_open() {
            return Err(JoinError::Other(format!(
                "contract `{id}` is not open ({:?})",
                c.state
            )));
        }
        c.state = ContractState::Cancelled;
        c.closed_tick = Some(at_tick);
        Ok(self.get(id)?)
    }

    /// Open contracts (id order).
    pub fn open_ids(&self) -> Vec<String> {
        self.by_id
            .values()
            .filter(|c| c.is_open())
            .map(|c| c.id.clone())
            .collect()
    }

    /// Open contracts involving a party id (actor or community string).
    pub fn involving(&self, party_id: &str) -> Vec<&Contract> {
        self.by_id
            .values()
            .filter(|c| c.obligor.id == party_id || c.obligee.id == party_id)
            .collect()
    }

    /// Overdue open contracts at tick.
    pub fn overdue(&self, current_tick: u64) -> Vec<&Contract> {
        self.by_id
            .values()
            .filter(|c| c.is_overdue(current_tick))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debt_fulfill_moves_currency() {
        let mut book = ContractBook::new();
        let mut from_led = CurrencyLedger::new();
        from_led.credit("currency_token", 100);
        let mut to_led = CurrencyLedger::new();
        let c = book
            .open_debt(
                ContractParty::actor("seed:1"),
                ContractParty::actor("seed:2"),
                vec![ContractTerm::currency("currency_token", 40)],
                10,
                Some(50),
                Some("town".into()),
            )
            .unwrap();
        assert!(c.is_open());
        assert!(!c.is_overdue(50));
        assert!(c.is_overdue(51));
        {
            let mut from = PartyAssets {
                stocks: None,
                bag: None,
                ledger: Some(&mut from_led),
            };
            let mut to = PartyAssets {
                stocks: None,
                bag: None,
                ledger: Some(&mut to_led),
            };
            book.fulfill(&c.id, 20, &mut from, &mut to).unwrap();
        }
        assert_eq!(from_led.get("currency_token"), 60);
        assert_eq!(to_led.get("currency_token"), 40);
        assert_eq!(book.get(&c.id).unwrap().state, ContractState::Fulfilled);
    }

    #[test]
    fn breach_without_transfer() {
        let mut book = ContractBook::new();
        let c = book
            .open_delivery(
                ContractParty::actor("seed:1"),
                ContractParty::community("port_ash"),
                vec![ContractTerm::item("grain", 5)],
                0,
                Some(10),
                Some("port_ash".into()),
                Some("recipe_bread".into()),
            )
            .unwrap();
        book.breach(&c.id, 11).unwrap();
        assert_eq!(book.get(&c.id).unwrap().state, ContractState::Breached);
    }

    #[test]
    fn tribute_resource_settle() {
        let mut book = ContractBook::new();
        let mut from_s = Stockpile::new();
        from_s.add("res_grain", 20);
        let mut to_s = Stockpile::new();
        let c = book
            .open_tribute(
                ContractParty::community("village_a"),
                ContractParty::community("port_ash"),
                vec![ContractTerm::resource("res_grain", 7)],
                0,
                None,
                Some("village_a".into()),
            )
            .unwrap();
        {
            let mut from = PartyAssets {
                stocks: Some(&mut from_s),
                bag: None,
                ledger: None,
            };
            let mut to = PartyAssets {
                stocks: Some(&mut to_s),
                bag: None,
                ledger: None,
            };
            book.fulfill(&c.id, 1, &mut from, &mut to).unwrap();
        }
        assert_eq!(from_s.get("res_grain"), 13);
        assert_eq!(to_s.get("res_grain"), 7);
    }

    #[test]
    fn cannot_fulfill_twice() {
        let mut book = ContractBook::new();
        let mut from_led = CurrencyLedger::new();
        from_led.credit("c", 10);
        let mut to_led = CurrencyLedger::new();
        let c = book
            .open_debt(
                ContractParty::actor("a"),
                ContractParty::actor("b"),
                vec![ContractTerm::currency("c", 5)],
                0,
                None,
                None,
            )
            .unwrap();
        {
            let mut from = PartyAssets {
                stocks: None,
                bag: None,
                ledger: Some(&mut from_led),
            };
            let mut to = PartyAssets {
                stocks: None,
                bag: None,
                ledger: Some(&mut to_led),
            };
            book.fulfill(&c.id, 1, &mut from, &mut to).unwrap();
            assert!(book.fulfill(&c.id, 2, &mut from, &mut to).is_err());
        }
    }
}

//! Resource catalog, stockpiles, and default currency balances.

use crate::error::JoinError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// A craftable / stockpile resource kind.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResourceDef {
    /// `res_*` id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// First era this resource appears in content.
    pub era_introduced: String,
    /// Free tags (metal, ore, food, …).
    #[serde(default)]
    pub tags: Vec<String>,
    /// Relative abundance weight for host world-gen.
    #[serde(default = "default_abundance")]
    pub baseline_abundance: f64,
    /// Biomes where this resource is naturally common (`general` = any).
    #[serde(default)]
    pub biome_tags: Vec<String>,
    /// Optional prose.
    #[serde(default)]
    pub description: Option<String>,
}

fn default_abundance() -> f64 {
    1.0
}

/// Loaded resource catalog.
#[derive(Debug, Clone, Default)]
pub struct ResourcePack {
    by_id: BTreeMap<String, ResourceDef>,
}

impl ResourcePack {
    /// Load all JSON arrays under `dir` (e.g. `data/resources/`).
    pub fn load_dir(dir: impl AsRef<Path>) -> Result<Self, JoinError> {
        let dir = dir.as_ref();
        let mut by_id = BTreeMap::new();
        if !dir.is_dir() {
            return Ok(Self { by_id });
        }
        for entry in fs::read_dir(dir).map_err(|e| JoinError::Io {
            path: dir.to_path_buf(),
            source: e,
        })? {
            let entry = entry.map_err(|e| JoinError::Io {
                path: dir.to_path_buf(),
                source: e,
            })?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let text = fs::read_to_string(&path).map_err(|e| JoinError::Io {
                path: path.clone(),
                source: e,
            })?;
            let arr: Vec<ResourceDef> =
                serde_json::from_str(&text).map_err(|e| JoinError::Parse {
                    path: path.clone(),
                    message: e.to_string(),
                })?;
            for def in arr {
                if by_id.insert(def.id.clone(), def).is_some() {
                    return Err(JoinError::Other(format!(
                        "duplicate resource id in {}",
                        path.display()
                    )));
                }
            }
        }
        Ok(Self { by_id })
    }

    /// Look up a resource.
    pub fn get(&self, id: &str) -> Option<&ResourceDef> {
        self.by_id.get(id)
    }

    /// All resource ids sorted.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.by_id.keys().map(|s| s.as_str())
    }

    /// Resources introduced in `era` (or earlier eras not filtered — host filters by era_introduced).
    pub fn for_era_introduced(&self, era: &str) -> Vec<&ResourceDef> {
        self.by_id
            .values()
            .filter(|r| r.era_introduced == era)
            .collect()
    }

    /// Count.
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// Empty?
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// Iterate all resource defs (id order).
    pub fn iter(&self) -> impl Iterator<Item = &ResourceDef> {
        self.by_id.values()
    }
}

/// Deterministic non-negative stock counts (`res_*` → qty).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Stockpile {
    /// Resource balances.
    #[serde(default)]
    pub amounts: BTreeMap<String, u64>,
}

impl Stockpile {
    /// Empty pile.
    pub fn new() -> Self {
        Self::default()
    }

    /// Current count (0 if missing).
    pub fn get(&self, resource_id: &str) -> u64 {
        self.amounts.get(resource_id).copied().unwrap_or(0)
    }

    /// Add quantity (saturating).
    pub fn add(&mut self, resource_id: impl Into<String>, amount: u64) {
        let id = resource_id.into();
        let e = self.amounts.entry(id).or_insert(0);
        *e = e.saturating_add(amount);
    }

    /// Spend if enough; else error.
    pub fn try_spend(&mut self, resource_id: &str, amount: u64) -> Result<(), JoinError> {
        let have = self.get(resource_id);
        if have < amount {
            return Err(JoinError::InsufficientResource {
                id: resource_id.to_string(),
                need: amount,
                have,
            });
        }
        if amount == 0 {
            return Ok(());
        }
        let left = have - amount;
        if left == 0 {
            self.amounts.remove(resource_id);
        } else {
            self.amounts.insert(resource_id.to_string(), left);
        }
        Ok(())
    }

    /// Whether all `need` amounts are covered.
    pub fn can_afford(&self, need: &BTreeMap<String, u64>) -> bool {
        need.iter().all(|(id, n)| self.get(id) >= *n)
    }

    /// Spend all entries in `need` atomically (all-or-nothing).
    pub fn try_spend_all(&mut self, need: &BTreeMap<String, u64>) -> Result<(), JoinError> {
        if !self.can_afford(need) {
            for (id, n) in need {
                let have = self.get(id);
                if have < *n {
                    return Err(JoinError::InsufficientResource {
                        id: id.clone(),
                        need: *n,
                        have,
                    });
                }
            }
        }
        for (id, n) in need {
            self.try_spend(id, *n)?;
        }
        Ok(())
    }
}

/// Currency balances keyed by currency id (default pack currency or host ids).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CurrencyLedger {
    /// `currency_*` → amount (minor units as u64).
    #[serde(default)]
    pub balances: BTreeMap<String, u64>,
}

impl CurrencyLedger {
    /// Empty ledger.
    pub fn new() -> Self {
        Self::default()
    }

    /// Balance for `currency_id`.
    pub fn get(&self, currency_id: &str) -> u64 {
        self.balances.get(currency_id).copied().unwrap_or(0)
    }

    /// Credit.
    pub fn credit(&mut self, currency_id: impl Into<String>, amount: u64) {
        let id = currency_id.into();
        let e = self.balances.entry(id).or_insert(0);
        *e = e.saturating_add(amount);
    }

    /// Debit if enough.
    pub fn try_debit(&mut self, currency_id: &str, amount: u64) -> Result<(), JoinError> {
        let have = self.get(currency_id);
        if have < amount {
            return Err(JoinError::InsufficientCurrency {
                id: currency_id.to_string(),
                need: amount,
                have,
            });
        }
        if amount == 0 {
            return Ok(());
        }
        let left = have - amount;
        if left == 0 {
            self.balances.remove(currency_id);
        } else {
            self.balances.insert(currency_id.to_string(), left);
        }
        Ok(())
    }

    /// Transfer from this ledger to `to`.
    pub fn transfer_to(
        &mut self,
        to: &mut CurrencyLedger,
        currency_id: &str,
        amount: u64,
    ) -> Result<(), JoinError> {
        self.try_debit(currency_id, amount)?;
        to.credit(currency_id, amount);
        Ok(())
    }
}

/// Baseline abundance for resources introduced in `era` (exact match).
///
/// Hosts merge earlier eras themselves when building a multi-era world.
pub fn era_resource_baselines<'a>(
    pack: &'a ResourcePack,
    era: &str,
) -> BTreeMap<&'a str, f64> {
    pack.by_id
        .iter()
        .filter(|(_, r)| r.era_introduced == era)
        .map(|(id, r)| (id.as_str(), r.baseline_abundance))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::workspace_data_dir;

    #[test]
    fn load_workspace_resources() {
        let p = ResourcePack::load_dir(workspace_data_dir().join("resources")).unwrap();
        assert!(p.get("res_grain").is_some());
        assert!(p.get("res_copper_ore").is_some());
    }

    #[test]
    fn stockpile_spend_atomic() {
        let mut s = Stockpile::new();
        s.add("res_clay", 5);
        s.add("res_timber", 1);
        let mut need = BTreeMap::new();
        need.insert("res_clay".into(), 2);
        need.insert("res_timber".into(), 1);
        s.try_spend_all(&need).unwrap();
        assert_eq!(s.get("res_clay"), 3);
        assert_eq!(s.get("res_timber"), 0);
    }

    #[test]
    fn currency_transfer() {
        let mut a = CurrencyLedger::new();
        let mut b = CurrencyLedger::new();
        a.credit("currency_token", 10);
        a.transfer_to(&mut b, "currency_token", 4).unwrap();
        assert_eq!(a.get("currency_token"), 6);
        assert_eq!(b.get("currency_token"), 4);
    }
}

//! Food pack load and resolve → pure [`vital_graph::Action`].

use crate::error::JoinError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use vital_graph::Action;

/// Food definition from `data/foods/*.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FoodDef {
    /// Id (`food_*`).
    pub id: String,
    /// Display name.
    pub name: String,
    /// Canonical item class (`grain`, …) when dual-authored with the item catalog.
    #[serde(default)]
    pub item_class: Option<String>,
    /// Channel effects for Eat.
    pub effects: FoodEffects,
    /// Must be `"eat"` in v0.
    pub required_action_kind: String,
}

/// Numeric effects mapped to [`Action::Eat`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FoodEffects {
    /// Hunger relief.
    pub hunger_relief: f64,
    /// Thirst relief.
    pub thirst_relief: f64,
    /// Stamina gain.
    pub stamina_gain: f64,
}

/// Loaded foods by id.
#[derive(Debug, Clone, Default)]
pub struct FoodPack {
    foods: BTreeMap<String, FoodDef>,
}

impl FoodPack {
    /// Load all `*.json` food objects from a directory.
    pub fn load_dir(path: impl AsRef<Path>) -> Result<Self, JoinError> {
        let dir = path.as_ref();
        let mut foods = BTreeMap::new();
        for entry in fs::read_dir(dir).map_err(|source| JoinError::Io {
            path: dir.to_path_buf(),
            source,
        })? {
            let entry = entry.map_err(|source| JoinError::Io {
                path: dir.to_path_buf(),
                source,
            })?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let def: FoodDef = read_json(&path)?;
            if foods.insert(def.id.clone(), def).is_some() {
                return Err(JoinError::DuplicateId { id: "food".into() });
            }
        }
        Ok(Self { foods })
    }

    /// Lookup by id.
    pub fn get(&self, id: &str) -> Option<&FoodDef> {
        self.foods.get(id)
    }
}

/// Resolve food id to pure numeric [`Action::Eat`].
pub fn resolve_food(foods: &FoodPack, food_id: &str) -> Result<Action, JoinError> {
    let def = foods.get(food_id).ok_or_else(|| JoinError::UnknownFood {
        id: food_id.to_string(),
    })?;
    if def.required_action_kind != "eat" {
        return Err(JoinError::Other(format!(
            "food `{food_id}` required_action_kind must be eat"
        )));
    }
    Ok(Action::Eat {
        hunger_relief: def.effects.hunger_relief,
        thirst_relief: def.effects.thirst_relief,
        stamina_gain: def.effects.stamina_gain,
    })
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, JoinError> {
    let text = fs::read_to_string(path).map_err(|source| JoinError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if has_json_comment(&text) {
        return Err(JoinError::Parse {
            path: path.to_path_buf(),
            message: "forbidden // comments".into(),
        });
    }
    serde_json::from_str(&text).map_err(|e| JoinError::Parse {
        path: path.to_path_buf(),
        message: e.to_string(),
    })
}

fn has_json_comment(text: &str) -> bool {
    let mut in_string = false;
    let mut escape = false;
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if in_string {
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_string = true;
            i += 1;
            continue;
        }
        if c == '/' && i + 1 < bytes.len() && bytes[i + 1] as char == '/' {
            return true;
        }
        i += 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::workspace_data_dir;

    #[test]
    fn resolve_food_grain() {
        let foods = FoodPack::load_dir(workspace_data_dir().join("foods")).unwrap();
        let act = resolve_food(&foods, "food_grain").unwrap();
        assert_eq!(
            act,
            Action::Eat {
                hunger_relief: 20.0,
                thirst_relief: 0.0,
                stamina_gain: 5.0,
            }
        );
    }
}

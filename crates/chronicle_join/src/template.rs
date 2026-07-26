//! Body template pack (`data/body_templates/`).

use crate::error::JoinError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use vital_graph::{ChannelLimits, PassiveRates};

/// Min/max roll range for a starting channel.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MinMax {
    /// Inclusive min.
    pub min: f64,
    /// Inclusive max (lerp uses [0,1) so max is exclusive upper in practice if min!=max).
    pub max: f64,
}

/// Starting channel ranges.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StartingRanges {
    /// Health range.
    pub health: MinMax,
    /// Stamina range.
    pub stamina: MinMax,
    /// Hunger range.
    pub hunger: MinMax,
    /// Thirst range.
    pub thirst: MinMax,
    /// Fatigue range.
    pub fatigue: MinMax,
}

/// Optional multipliers applied from profile tags (sorted product).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RateMultipliers {
    /// Fatigue rate mult.
    #[serde(default)]
    pub fatigue_per_tick: Option<f64>,
    /// Stamina regen mult.
    #[serde(default)]
    pub stamina_regen_per_tick: Option<f64>,
    /// Hunger rate mult.
    #[serde(default)]
    pub hunger_per_tick: Option<f64>,
    /// Thirst rate mult.
    #[serde(default)]
    pub thirst_per_tick: Option<f64>,
    /// Max health mult.
    #[serde(default)]
    pub max_health: Option<f64>,
    /// Max stamina mult.
    #[serde(default)]
    pub max_stamina: Option<f64>,
}

/// Body template record.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BodyTemplate {
    /// Template id.
    pub id: String,
    /// Channel limits.
    pub limits: ChannelLimits,
    /// Passive rates.
    pub rates: PassiveRates,
    /// Starting ranges.
    pub starting: StartingRanges,
    /// Tag → multipliers.
    #[serde(default)]
    pub tag_multipliers: BTreeMap<String, RateMultipliers>,
}

/// Loaded templates by id.
#[derive(Debug, Clone, Default)]
pub struct BodyTemplatePack {
    templates: BTreeMap<String, BodyTemplate>,
}

impl BodyTemplatePack {
    /// Load all template JSON objects from a directory.
    pub fn load_dir(path: impl AsRef<Path>) -> Result<Self, JoinError> {
        let dir = path.as_ref();
        let mut templates = BTreeMap::new();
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
            let text = fs::read_to_string(&path).map_err(|source| JoinError::Io {
                path: path.clone(),
                source,
            })?;
            if text.contains("//") && has_json_comment(&text) {
                return Err(JoinError::Parse {
                    path: path.clone(),
                    message: "forbidden // comments".into(),
                });
            }
            let t: BodyTemplate = serde_json::from_str(&text).map_err(|e| JoinError::Parse {
                path: path.clone(),
                message: e.to_string(),
            })?;
            let id = t.id.clone();
            if templates.insert(id.clone(), t).is_some() {
                return Err(JoinError::DuplicateId { id });
            }
        }
        Ok(Self { templates })
    }

    /// Lookup template.
    pub fn get(&self, id: &str) -> Option<&BodyTemplate> {
        self.templates.get(id)
    }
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
    fn load_humanoid() {
        let pack = BodyTemplatePack::load_dir(workspace_data_dir().join("body_templates")).unwrap();
        let t = pack.get("humanoid_default").unwrap();
        assert_eq!(t.limits.max_health, 100.0);
    }
}

//! Item class catalog: food, drink, weapons, tools, and occupation goods.

use crate::context::{ContextState, SkillReq, TechAccess, UseRequirement};
use crate::error::JoinError;
use era_skills::{Profile, Rank};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use vital_graph::Action;

/// Broad item category for filtering and host UI.
///
/// Stable across historical / fantasy / modern packs — do not overload with
/// setting-specific kinds; use [`ItemDomain`] + [`ItemClassDef::family`] instead.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    /// Edible solid / ration.
    Food,
    /// Drinkable; usually thirst relief.
    Drink,
    /// Arms for hunt or fight (kit-secondary; still cataloged).
    Weapon,
    /// Work implement (plow, staff, cart).
    Tool,
    /// Storage vessel etc.
    Container,
    /// Refined stock (ingots, cloth).
    Material,
    /// Body protection (helmet, scale, shield as armor-primary).
    Armor,
    /// Catch-all (tokens, books, …).
    Other,
}

/// Content layer for future-proof multi-setting packs without id collisions.
///
/// Hosts that only load historical packs never see fantasy/modern classes.
/// Cross-game interop requires **shared class ids** (or an explicit host map).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum ItemDomain {
    /// Hard-historical reference (default NEO/BRZ/… packs).
    #[default]
    Historical,
    /// Speculative / magic setting extensions.
    Fantasy,
    /// Industrial → contemporary extensions.
    Modern,
}

/// Consume effects mapped to [`Action::Eat`] (food and drink share the channel path).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConsumeEffects {
    /// Hunger relief.
    pub hunger_relief: f64,
    /// Thirst relief.
    pub thirst_relief: f64,
    /// Stamina gain.
    pub stamina_gain: f64,
}

/// Suggested skill to use an item class effectively.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ItemSkillHint {
    /// Skill id.
    pub skill_id: String,
    /// Minimum rank (default basic).
    #[serde(default = "default_rank")]
    pub min_rank: Rank,
}

fn default_rank() -> Rank {
    Rank::Basic
}

/// Canonical item class definition.
///
/// **Interop contract:** `id` is the portable token. Hosts that accept foreign
/// crafted goods **must** know this id (or map it). Prefer adding new ids over
/// renaming; use [`Self::supersedes`] for migrations. Use [`Self::family`] for
/// weaker cross-game fallback equivalence.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ItemClassDef {
    /// Stable host token (`grain`, `bronze_spear`, …). Never put mesh paths here.
    pub id: String,
    /// Display name (host may re-skin copy).
    pub name: String,
    /// Category (food/weapon/tool/…).
    pub kind: ItemKind,
    /// Setting layer: historical (default), fantasy, or modern.
    #[serde(default)]
    pub domain: ItemDomain,
    /// First era this class appears in the reference timeline.
    pub era_introduced: String,
    /// Function family for fallback equivalence (`weapon.melee.polearm`, …).
    #[serde(default)]
    pub family: Option<String>,
    /// Free tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Optional prose.
    #[serde(default)]
    pub description: Option<String>,
    /// Context tech that makes this class commonly available.
    #[serde(default)]
    pub common_via_tech: Vec<String>,
    /// Jobs that typically produce or use this class.
    #[serde(default)]
    pub related_occupations: Vec<String>,
    /// Occupation tags that typically use this class.
    #[serde(default)]
    pub occupation_tags: Vec<String>,
    /// If set, can resolve to body Eat action (food/drink).
    #[serde(default)]
    pub consume: Option<ConsumeEffects>,
    /// Suggested personal skills for competent use.
    #[serde(default)]
    pub use_skills: Vec<ItemSkillHint>,
    /// Tech typically required for world-common use.
    #[serde(default)]
    pub required_tech: Vec<String>,
    /// Older class ids this replaces (content migration / future-proofing).
    #[serde(default)]
    pub supersedes: Vec<String>,
}

/// Loaded item class catalog.
#[derive(Debug, Clone, Default)]
pub struct ItemClassPack {
    by_id: BTreeMap<String, ItemClassDef>,
}

impl ItemClassPack {
    /// Load JSON arrays under `dir` (e.g. `data/items/`).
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
            let arr: Vec<ItemClassDef> =
                serde_json::from_str(&text).map_err(|e| JoinError::Parse {
                    path: path.clone(),
                    message: e.to_string(),
                })?;
            for def in arr {
                if by_id.insert(def.id.clone(), def).is_some() {
                    return Err(JoinError::Other(format!(
                        "duplicate item class in {}",
                        path.display()
                    )));
                }
            }
        }
        Ok(Self { by_id })
    }

    /// Lookup.
    pub fn get(&self, id: &str) -> Option<&ItemClassDef> {
        self.by_id.get(id)
    }

    /// Require known class.
    pub fn require(&self, id: &str) -> Result<&ItemClassDef, JoinError> {
        self.get(id)
            .ok_or_else(|| JoinError::UnknownItemClass { id: id.to_string() })
    }

    /// All ids sorted.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.by_id.keys().map(|s| s.as_str())
    }

    /// Filter by kind.
    pub fn by_kind(&self, kind: ItemKind) -> Vec<&ItemClassDef> {
        self.by_id.values().filter(|i| i.kind == kind).collect()
    }

    /// Item classes related to an occupation id (explicit link or occupation tags on profile later).
    pub fn for_occupation(&self, occupation_id: &str) -> Vec<&ItemClassDef> {
        self.by_id
            .values()
            .filter(|i| i.related_occupations.iter().any(|j| j == occupation_id))
            .collect()
    }

    /// Item classes matching any of the occupation tags.
    pub fn for_occupation_tags(&self, tags: &[String]) -> Vec<&ItemClassDef> {
        self.by_id
            .values()
            .filter(|i| {
                i.occupation_tags
                    .iter()
                    .any(|t| tags.iter().any(|pt| pt == t))
            })
            .collect()
    }

    /// Foods and drinks (consumables).
    pub fn consumables(&self) -> Vec<&ItemClassDef> {
        self.by_id
            .values()
            .filter(|i| matches!(i.kind, ItemKind::Food | ItemKind::Drink) && i.consume.is_some())
            .collect()
    }

    /// Weapons.
    pub fn weapons(&self) -> Vec<&ItemClassDef> {
        self.by_kind(ItemKind::Weapon)
    }

    /// Filter by setting domain.
    pub fn by_domain(&self, domain: ItemDomain) -> Vec<&ItemClassDef> {
        self.by_id
            .values()
            .filter(|i| i.domain == domain)
            .collect()
    }

    /// All classes sharing a function family (for fallback equivalence).
    pub fn by_family(&self, family: &str) -> Vec<&ItemClassDef> {
        self.by_id
            .values()
            .filter(|i| i.family.as_deref() == Some(family))
            .collect()
    }

    /// Resolve id, or if unknown, first class with same `family` as a known hint.
    ///
    /// Prefer exact id for strong interop; family is a graceful degrade.
    pub fn resolve_equivalent(&self, class_id: &str, fallback_family: Option<&str>) -> Option<&ItemClassDef> {
        if let Some(def) = self.get(class_id) {
            return Some(def);
        }
        let family = fallback_family.or_else(|| {
            // If id was superseded, find who supersedes it
            self.by_id
                .values()
                .find(|d| d.supersedes.iter().any(|s| s == class_id))
                .and_then(|d| d.family.as_deref())
        })?;
        self.by_family(family).into_iter().next()
    }

    /// Whether this pack can honor a portable class id (exact or supersession).
    pub fn supports_class(&self, class_id: &str) -> bool {
        self.get(class_id).is_some()
            || self
                .by_id
                .values()
                .any(|d| d.supersedes.iter().any(|s| s == class_id))
    }

    /// Count.
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// Empty?
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

/// Whether this item class is commonly available given context tech / item list.
pub fn item_is_commonly_available(context: &ContextState, item: &ItemClassDef) -> bool {
    if context.has_item_class(&item.id) {
        return true;
    }
    item.common_via_tech.iter().any(|t| context.has_tech(t))
}

/// Build a default [`UseRequirement`] for using an item class in the world.
///
/// - `required_item_classes` = this class  
/// - tech from `required_tech` or `common_via_tech`  
/// - skills from `use_skills`  
/// Host may edit the returned requirement.
pub fn use_requirement_for_item(item: &ItemClassDef) -> UseRequirement {
    let required_tech = if !item.required_tech.is_empty() {
        item.required_tech.clone()
    } else {
        item.common_via_tech.clone()
    };
    UseRequirement {
        id: format!("use_{}", item.id),
        required_tech,
        tech_access: TechAccess::ContextOrPersonalUnlock,
        required_item_classes: vec![item.id.clone()],
        required_skills: item
            .use_skills
            .iter()
            .map(|s| SkillReq::new(&s.skill_id, s.min_rank))
            .collect(),
        frontier_effectiveness_bonus: 1.15,
    }
}

/// Resolve food/drink item class to [`Action::Eat`] via catalog `consume` block.
pub fn resolve_consume(items: &ItemClassPack, item_class_id: &str) -> Result<Action, JoinError> {
    let def = items.require(item_class_id)?;
    let effects = def.consume.as_ref().ok_or_else(|| {
        JoinError::Other(format!(
            "item class `{item_class_id}` is not consumable (no consume block)"
        ))
    })?;
    if !matches!(def.kind, ItemKind::Food | ItemKind::Drink) {
        return Err(JoinError::Other(format!(
            "item class `{item_class_id}` kind {:?} is not food/drink",
            def.kind
        )));
    }
    Ok(Action::Eat {
        hunger_relief: effects.hunger_relief,
        thirst_relief: effects.thirst_relief,
        stamina_gain: effects.stamina_gain,
    })
}

/// Item classes a profile's occupation typically cares about (catalog + optional job field).
pub fn items_for_profile_occupation(
    items: &ItemClassPack,
    profile: &Profile,
    typical_from_job: &[String],
) -> Vec<String> {
    let mut set = std::collections::BTreeSet::new();
    for id in typical_from_job {
        if items.get(id).is_some() {
            set.insert(id.clone());
        }
    }
    for i in items.for_occupation(&profile.occupation_id) {
        set.insert(i.id.clone());
    }
    for i in items.for_occupation_tags(&profile.tags) {
        set.insert(i.id.clone());
    }
    set.into_iter().collect()
}

/// Derive common item classes for context from catalog + tech flags (and existing list).
pub fn derive_context_item_classes(
    items: &ItemClassPack,
    context: &ContextState,
) -> Vec<String> {
    let mut set = std::collections::BTreeSet::new();
    for ic in &context.item_classes {
        set.insert(ic.clone());
    }
    for item in items.by_id.values() {
        if item_is_commonly_available(context, item) {
            set.insert(item.id.clone());
        }
    }
    set.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::{mint, workspace_data_dir, MintConstraints};

    fn pack() -> ItemClassPack {
        ItemClassPack::load_dir(workspace_data_dir().join("items")).unwrap()
    }

    #[test]
    fn load_items_by_kind() {
        let p = pack();
        assert!(p.get("grain").is_some());
        assert!(p.get("bronze_spear").is_some());
        assert!(p.get("water").is_some());
        assert!(!p.by_kind(ItemKind::Food).is_empty());
        assert!(!p.by_kind(ItemKind::Drink).is_empty());
        assert!(!p.weapons().is_empty());
        assert!(p.supports_class("bronze_spear"));
        let spear = p.require("bronze_spear").unwrap();
        assert_eq!(spear.domain, ItemDomain::Historical);
        assert_eq!(spear.family.as_deref(), Some("weapon.melee.polearm"));
        assert!(!p.by_family("weapon.melee.polearm").is_empty());
        assert!(p.get("steel_sword").unwrap().domain == ItemDomain::Modern);
        assert!(p.get("bronze_helmet").unwrap().kind == ItemKind::Armor);
    }

    #[test]
    fn consume_grain_and_water() {
        let p = pack();
        let eat = resolve_consume(&p, "grain").unwrap();
        assert!(matches!(
            eat,
            Action::Eat {
                hunger_relief: 20.0,
                ..
            }
        ));
        let drink = resolve_consume(&p, "water").unwrap();
        assert!(matches!(
            drink,
            Action::Eat {
                thirst_relief: 25.0,
                ..
            }
        ));
    }

    #[test]
    fn smith_related_items() {
        let p = pack();
        let related = p.for_occupation("job_bronze_smith");
        assert!(related.iter().any(|i| i.id == "bronze_spear"));
    }

    #[test]
    fn common_via_tech() {
        let p = pack();
        let spear = p.require("bronze_spear").unwrap();
        let mut ctx = ContextState::new("t");
        assert!(!item_is_commonly_available(&ctx, spear));
        ctx.tech_flags.insert("tech_bronze".into());
        assert!(item_is_commonly_available(&ctx, spear));
    }

    #[test]
    fn use_requirement_includes_weapon_skill() {
        let p = pack();
        let spear = p.require("bronze_spear").unwrap();
        let req = use_requirement_for_item(spear);
        assert!(req.required_item_classes.contains(&"bronze_spear".into()));
        assert!(!req.required_skills.is_empty());
    }

    #[test]
    fn profile_occupation_items() {
        let items = pack();
        let content = era_skills::ContentPack::load_dir(workspace_data_dir()).unwrap();
        let smith = mint(
            &content,
            "BRZ",
            1,
            &MintConstraints {
                occupation_id: Some("job_bronze_smith".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let typical = content
            .get_occupation("job_bronze_smith")
            .map(|o| o.typical_item_classes.clone())
            .unwrap_or_default();
        let list = items_for_profile_occupation(&items, &smith, &typical);
        assert!(list.iter().any(|i| i == "bronze_spear"));
    }
}

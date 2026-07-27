//! Craft recipes, self-craft eligibility, commission matching, common availability.

use crate::context::ContextState;
use crate::error::JoinError;
use crate::resources::Stockpile;
use era_skills::{Profile, Rank};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Skill gate on a recipe.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecipeSkillReq {
    /// Skill id.
    pub skill_id: String,
    /// Minimum rank (default basic).
    #[serde(default = "default_rank")]
    pub min_rank: Rank,
}

fn default_rank() -> Rank {
    Rank::Basic
}

/// Craft recipe: resources + skills → item class.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecipeDef {
    /// `recipe_*` id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Host inventory / market token produced.
    pub output_item_class: String,
    /// How many units produced.
    #[serde(default = "default_out")]
    pub output_count: u32,
    /// `res_*` → count consumed.
    #[serde(default)]
    pub inputs: BTreeMap<String, u64>,
    /// Skills required on the crafter.
    pub required_skills: Vec<RecipeSkillReq>,
    /// Optional personal tech unlocks (not enforced if empty).
    #[serde(default)]
    pub required_tech: Vec<String>,
    /// If context has any of these techs, output is **commonly available**.
    #[serde(default)]
    pub common_via_tech: Vec<String>,
}

fn default_out() -> u32 {
    1
}

/// Loaded recipes.
#[derive(Debug, Clone, Default)]
pub struct RecipePack {
    by_id: BTreeMap<String, RecipeDef>,
}

impl RecipePack {
    /// Load JSON arrays under `dir`.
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
            let arr: Vec<RecipeDef> = serde_json::from_str(&text).map_err(|e| JoinError::Parse {
                path: path.clone(),
                message: e.to_string(),
            })?;
            for def in arr {
                if by_id.insert(def.id.clone(), def).is_some() {
                    return Err(JoinError::Other(format!(
                        "duplicate recipe in {}",
                        path.display()
                    )));
                }
            }
        }
        Ok(Self { by_id })
    }

    /// Get recipe.
    pub fn get(&self, id: &str) -> Option<&RecipeDef> {
        self.by_id.get(id)
    }

    /// Require recipe.
    pub fn require(&self, id: &str) -> Result<&RecipeDef, JoinError> {
        self.get(id)
            .ok_or_else(|| JoinError::UnknownRecipe { id: id.to_string() })
    }

    /// All recipes.
    pub fn iter(&self) -> impl Iterator<Item = &RecipeDef> {
        self.by_id.values()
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

/// Skills the profile lacks for this recipe.
pub fn missing_craft_skills(profile: &Profile, recipe: &RecipeDef) -> Vec<String> {
    recipe
        .required_skills
        .iter()
        .filter(|r| !profile.has_skill_at(&r.skill_id, r.min_rank))
        .map(|r| r.skill_id.clone())
        .collect()
}

/// Whether profile can perform the recipe (skills only).
pub fn can_craft_skills(profile: &Profile, recipe: &RecipeDef) -> bool {
    missing_craft_skills(profile, recipe).is_empty()
}

/// Whether stocks cover inputs.
pub fn can_craft_stocks(stocks: &Stockpile, recipe: &RecipeDef) -> bool {
    stocks.can_afford(&recipe.inputs)
}

/// Full craft eligibility: skills + stocks.
pub fn can_craft(profile: &Profile, stocks: &Stockpile, recipe: &RecipeDef) -> Result<(), JoinError> {
    let miss = missing_craft_skills(profile, recipe);
    if !miss.is_empty() {
        return Err(JoinError::CraftSkillsUnmet {
            recipe: recipe.id.clone(),
            missing: miss,
        });
    }
    if !can_craft_stocks(stocks, recipe) {
        for (id, n) in &recipe.inputs {
            let have = stocks.get(id);
            if have < *n {
                return Err(JoinError::InsufficientResource {
                    id: id.clone(),
                    need: *n,
                    have,
                });
            }
        }
    }
    Ok(())
}

/// Spend inputs if [`can_craft`] succeeds. Returns output item class + count.
///
/// Host creates inventory instances; kit only validates competence + stock.
pub fn craft(
    profile: &Profile,
    stocks: &mut Stockpile,
    recipe: &RecipeDef,
) -> Result<(String, u32), JoinError> {
    can_craft(profile, stocks, recipe)?;
    stocks.try_spend_all(&recipe.inputs)?;
    Ok((recipe.output_item_class.clone(), recipe.output_count))
}

/// Profiles that can craft `recipe` (skills only), scored by total rank points.
///
/// Returns `(index, score)` descending. Higher score = better specialist.
pub fn find_crafters(population: &[&Profile], recipe: &RecipeDef) -> Vec<(usize, u32)> {
    let mut out = Vec::new();
    for (i, p) in population.iter().enumerate() {
        if !can_craft_skills(p, recipe) {
            continue;
        }
        let score: u32 = recipe
            .required_skills
            .iter()
            .map(|r| {
                match p.skill_ranks.get(&r.skill_id).copied().unwrap_or(Rank::Basic) {
                    Rank::Basic => 1,
                    Rank::Intermediate => 2,
                    Rank::Advanced => 3,
                }
            })
            .sum();
        out.push((i, score));
    }
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

/// Item class is **commonly available** if listed on context, or any recipe
/// that produces it has `common_via_tech` present in context.
///
/// Prefer [`crate::items::item_is_commonly_available`] when an [`crate::items::ItemClassPack`]
/// is loaded (catalog is authoritative).
pub fn is_commonly_available(
    context: &ContextState,
    recipes: &RecipePack,
    item_class: &str,
) -> bool {
    if context.has_item_class(item_class) {
        return true;
    }
    for r in recipes.iter() {
        if r.output_item_class == item_class {
            if r.common_via_tech
                .iter()
                .any(|t| context.has_tech(t))
            {
                return true;
            }
        }
    }
    false
}

/// Common availability using the item catalog (preferred).
pub fn is_commonly_available_item(
    context: &ContextState,
    items: &crate::items::ItemClassPack,
    item_class: &str,
) -> bool {
    match items.get(item_class) {
        Some(def) => crate::items::item_is_commonly_available(context, def),
        None => context.has_item_class(item_class),
    }
}

/// Derive suggested common item classes from context tech flags + recipe table.
pub fn derive_common_item_classes(
    context: &ContextState,
    recipes: &RecipePack,
) -> Vec<String> {
    let mut set = std::collections::BTreeSet::new();
    for ic in &context.item_classes {
        set.insert(ic.clone());
    }
    for r in recipes.iter() {
        if r.common_via_tech.iter().any(|t| context.has_tech(t)) {
            set.insert(r.output_item_class.clone());
        }
    }
    set.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::ResourcePack;
    use era_skills::{mint, workspace_data_dir, MintConstraints};

    fn packs() -> (era_skills::ContentPack, RecipePack) {
        let data = workspace_data_dir();
        (
            era_skills::ContentPack::load_dir(&data).unwrap(),
            RecipePack::load_dir(data.join("recipes")).unwrap(),
        )
    }

    #[test]
    fn load_recipes() {
        let (_, r) = packs();
        assert!(r.get("recipe_bronze_spear").is_some());
        assert!(r.get("recipe_pottery_vessel").is_some());
    }

    #[test]
    fn smith_can_craft_spear_with_stock() {
        let (pack, recipes) = packs();
        let _res = ResourcePack::load_dir(workspace_data_dir().join("resources")).unwrap();
        let smith = mint(
            &pack,
            "BRZ",
            1,
            &MintConstraints {
                occupation_id: Some("job_bronze_smith".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let recipe = recipes.require("recipe_bronze_spear").unwrap();
        let mut stocks = Stockpile::new();
        stocks.add("res_bronze_ingot", 5);
        stocks.add("res_timber", 2);
        craft(&smith, &mut stocks, recipe).unwrap();
        assert_eq!(stocks.get("res_bronze_ingot"), 3);
    }

    #[test]
    fn blank_cannot_craft_spear() {
        let (pack, recipes) = packs();
        let blank = mint(
            &pack,
            "BRZ",
            2,
            &MintConstraints {
                unassigned: true,
                ..Default::default()
            },
        )
        .unwrap();
        let recipe = recipes.require("recipe_bronze_spear").unwrap();
        let stocks = Stockpile::new();
        assert!(can_craft(&blank, &stocks, recipe).is_err());
    }

    #[test]
    fn find_crafters_ranks_specialist() {
        let (pack, recipes) = packs();
        let smith = mint(
            &pack,
            "BRZ",
            3,
            &MintConstraints {
                occupation_id: Some("job_bronze_smith".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let farmer = mint(
            &pack,
            "NEO",
            4,
            &MintConstraints {
                occupation_id: Some("job_plant_selector".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let recipe = recipes.require("recipe_bronze_spear").unwrap();
        let ranked = find_crafters(&[&farmer, &smith], recipe);
        assert_eq!(ranked.len(), 1);
        assert_eq!(ranked[0].0, 1);
    }

    #[test]
    fn common_via_context_tech() {
        let (_, recipes) = packs();
        let mut ctx = ContextState::new("t");
        assert!(!is_commonly_available(&ctx, &recipes, "bronze_spear"));
        ctx.tech_flags.insert("tech_bronze".into());
        assert!(is_commonly_available(&ctx, &recipes, "bronze_spear"));
    }
}

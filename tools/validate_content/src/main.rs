//! Content validator for chronicle-kit `data/`.
//!
//! Strict JSON (no `//`), JSON Schema, closed-world skill refs, prereq DAG cycles.

use jsonschema::Validator;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("{0}")]
    Msg(String),
}

type Result<T> = std::result::Result<T, Error>;

fn main() -> ExitCode {
    let data_root = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("data"));

    match run(&data_root) {
        Ok(()) => {
            println!("content:validate OK ({})", data_root.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("content:validate FAILED: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(data_root: &Path) -> Result<()> {
    if !data_root.is_dir() {
        return Err(Error::Msg(format!(
            "data root not found: {}",
            data_root.display()
        )));
    }

    let schema_dir = data_root.join("schema");
    let pack_schema = load_validator(&schema_dir.join("pack.schema.json"))?;
    let skill_schema = load_validator(&schema_dir.join("skill.schema.json"))?;
    let occupation_schema = load_validator(&schema_dir.join("occupation.schema.json"))?;
    let era_schema = load_validator(&schema_dir.join("era.schema.json"))?;
    let body_schema = load_validator(&schema_dir.join("body_template.schema.json"))?;
    let food_schema = load_validator(&schema_dir.join("food.schema.json"))?;
    let context_schema = load_validator(&schema_dir.join("context.schema.json"))?;
    let golden_schema = load_validator(&schema_dir.join("golden.schema.json"))?;
    let resource_schema = load_validator(&schema_dir.join("resource.schema.json"))?;
    let recipe_schema = load_validator(&schema_dir.join("recipe.schema.json"))?;
    let item_schema = load_validator(&schema_dir.join("item_class.schema.json"))?;
    let animal_schema = load_validator(&schema_dir.join("animal.schema.json"))?;
    // Ensure passport schema file is valid JSON Schema (interop standard)
    let _passport_schema = load_validator(&schema_dir.join("passport.schema.json"))?;

    // pack.json
    let pack_path = data_root.join("pack.json");
    let pack_val = load_strict_json(&pack_path)?;
    validate_schema(&pack_schema, &pack_val, &pack_path)?;

    // eras
    let eras = load_object_dir(data_root.join("eras"), &era_schema, |v| {
        v.get("id")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| Error::Msg("era missing id".into()))
    })?;

    // skills (arrays in files)
    let skills = load_array_files(data_root.join("skills"), &skill_schema, "id")?;
    // occupations
    let occupations = load_array_files(data_root.join("occupations"), &occupation_schema, "id")?;

    // body templates
    let templates = load_object_dir(data_root.join("body_templates"), &body_schema, |v| {
        v.get("id")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| Error::Msg("body template missing id".into()))
    })?;

    // foods
    let foods = load_object_dir(data_root.join("foods"), &food_schema, |v| {
        v.get("id")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| Error::Msg("food missing id".into()))
    })?;

    // resources (optional)
    let resources_dir = data_root.join("resources");
    let resources = if resources_dir.is_dir() {
        load_array_files(resources_dir, &resource_schema, "id")?
    } else {
        HashMap::new()
    };

    // animals (optional PVE / ecosystem)
    let animals_dir = data_root.join("animals");
    let animals = if animals_dir.is_dir() {
        load_array_files(animals_dir, &animal_schema, "id")?
    } else {
        HashMap::new()
    };
    for (aid, animal) in &animals {
        if let Some(y) = animal.get("yields").and_then(|v| v.as_object()) {
            for rid in y.keys() {
                if !resources.is_empty() && !resources.contains_key(rid) {
                    return Err(Error::Msg(format!(
                        "animal `{aid}` unknown yield resource `{rid}`"
                    )));
                }
            }
        }
        if let Some(skill) = animal
            .get("danger")
            .and_then(|d| d.get("hunt_skill_id"))
            .and_then(|x| x.as_str())
        {
            if !skills.contains_key(skill) {
                return Err(Error::Msg(format!(
                    "animal `{aid}` unknown hunt skill `{skill}`"
                )));
            }
        }
        if let Some(prefs) = animal.get("prey_preference").and_then(|v| v.as_array()) {
            for p in prefs {
                if let Some(pid) = p.as_str() {
                    if !animals.contains_key(pid) {
                        return Err(Error::Msg(format!(
                            "animal `{aid}` unknown prey `{pid}`"
                        )));
                    }
                }
            }
        }
    }

    // item classes (optional)
    let items_dir = data_root.join("items");
    let items = if items_dir.is_dir() {
        load_array_files(items_dir, &item_schema, "id")?
    } else {
        HashMap::new()
    };
    for (iid, item) in &items {
        if let Some(arr) = item.get("use_skills").and_then(|v| v.as_array()) {
            for req in arr {
                if let Some(sid) = req.get("skill_id").and_then(|x| x.as_str()) {
                    if !skills.contains_key(sid) {
                        return Err(Error::Msg(format!(
                            "item `{iid}` unknown use skill `{sid}`"
                        )));
                    }
                }
            }
        }
        if let Some(arr) = item.get("related_occupations").and_then(|v| v.as_array()) {
            for o in arr {
                if let Some(oid) = o.as_str() {
                    if !occupations.contains_key(oid) {
                        return Err(Error::Msg(format!(
                            "item `{iid}` unknown occupation `{oid}`"
                        )));
                    }
                }
            }
        }
    }

    // recipes (optional) — skill refs closed-world
    let recipes_dir = data_root.join("recipes");
    let recipes = if recipes_dir.is_dir() {
        load_array_files(recipes_dir, &recipe_schema, "id")?
    } else {
        HashMap::new()
    };
    for (rid, recipe) in &recipes {
        if let Some(arr) = recipe.get("required_skills").and_then(|v| v.as_array()) {
            for req in arr {
                if let Some(sid) = req.get("skill_id").and_then(|x| x.as_str()) {
                    if !skills.contains_key(sid) {
                        return Err(Error::Msg(format!(
                            "recipe `{rid}` unknown skill `{sid}`"
                        )));
                    }
                }
            }
        }
        if let Some(obj) = recipe.get("inputs").and_then(|v| v.as_object()) {
            for key in obj.keys() {
                if !resources.is_empty() && !resources.contains_key(key) {
                    return Err(Error::Msg(format!(
                        "recipe `{rid}` unknown resource input `{key}`"
                    )));
                }
            }
        }
        if let Some(out) = recipe.get("output_item_class").and_then(|v| v.as_str()) {
            if !items.is_empty() && !items.contains_key(out) {
                return Err(Error::Msg(format!(
                    "recipe `{rid}` unknown output item class `{out}`"
                )));
            }
        }
    }

    // foods → item_class closed-world when catalog present
    for (fid, food) in &foods {
        if let Some(ic) = food.get("item_class").and_then(|v| v.as_str()) {
            if !items.is_empty() && !items.contains_key(ic) {
                return Err(Error::Msg(format!(
                    "food `{fid}` unknown item_class `{ic}`"
                )));
            }
        }
    }

    // occupations typical_item_classes + resource_affinity closed-world
    for (oid, job) in &occupations {
        if let Some(arr) = job.get("typical_item_classes").and_then(|v| v.as_array()) {
            for ic in arr {
                if let Some(id) = ic.as_str() {
                    if !items.is_empty() && !items.contains_key(id) {
                        return Err(Error::Msg(format!(
                            "occupation `{oid}` unknown typical item `{id}`"
                        )));
                    }
                }
            }
        }
        if let Some(aff) = job.get("resource_affinity").and_then(|v| v.as_object()) {
            for (rid, w) in aff {
                if !resources.is_empty() && !resources.contains_key(rid) {
                    return Err(Error::Msg(format!(
                        "occupation `{oid}` unknown resource_affinity key `{rid}`"
                    )));
                }
                if let Some(n) = w.as_f64() {
                    if !n.is_finite() || n < 0.0 {
                        return Err(Error::Msg(format!(
                            "occupation `{oid}` resource_affinity `{rid}` must be finite ≥ 0"
                        )));
                    }
                }
            }
        }
    }

    // world contexts (optional dir; free-string tech flags)
    let contexts_dir = data_root.join("contexts");
    let contexts = if contexts_dir.is_dir() {
        load_object_dir(contexts_dir, &context_schema, |v| {
            v.get("id")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string())
                .ok_or_else(|| Error::Msg("context missing id".into()))
        })?
    } else {
        HashMap::new()
    };
    for (cid, ctx) in &contexts {
        if let Some(arr) = ctx.get("item_classes").and_then(|v| v.as_array()) {
            for ic in arr {
                if let Some(id) = ic.as_str() {
                    if !items.is_empty() && !items.contains_key(id) {
                        return Err(Error::Msg(format!(
                            "context `{cid}` unknown item_class `{id}`"
                        )));
                    }
                }
            }
        }
    }

    // golden fixtures (optional)
    let fixtures_dir = data_root.join("fixtures");
    if fixtures_dir.is_dir() {
        for entry in fs::read_dir(&fixtures_dir).map_err(|e| Error::Msg(e.to_string()))? {
            let entry = entry.map_err(|e| Error::Msg(e.to_string()))?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let val = load_strict_json(&path)?;
            validate_schema(&golden_schema, &val, &path)?;
        }
    }

    // uniqueness already enforced in loaders via map insert

    // closed-world: occupation skill_ids and skill prereqs/interlinks ⊆ skills
    let skill_ids: HashSet<String> = skills.keys().cloned().collect();
    for (job_id, job) in &occupations {
        let skill_list = job
            .get("skill_ids")
            .and_then(|v| v.as_array())
            .ok_or_else(|| Error::Msg(format!("occupation {job_id} missing skill_ids")))?;
        for s in skill_list {
            let sid = s
                .as_str()
                .ok_or_else(|| Error::Msg(format!("occupation {job_id} non-string skill id")))?;
            if !skill_ids.contains(sid) {
                return Err(Error::Msg(format!(
                    "closed-world: occupation {job_id} references unknown skill {sid}"
                )));
            }
        }
    }

    for (sid, skill) in &skills {
        for field in ["prerequisites", "interlinks"] {
            let arr = skill
                .get(field)
                .and_then(|v| v.as_array())
                .ok_or_else(|| Error::Msg(format!("skill {sid} missing {field}")))?;
            for s in arr {
                let ref_id = s
                    .as_str()
                    .ok_or_else(|| Error::Msg(format!("skill {sid} non-string id in {field}")))?;
                if !skill_ids.contains(ref_id) {
                    return Err(Error::Msg(format!(
                        "closed-world: skill {sid} {field} references unknown skill {ref_id}"
                    )));
                }
            }
        }
    }

    // prereq DAG cycles
    detect_prereq_cycles(&skills)?;

    // era default_body_template must exist
    for (era_id, era) in &eras {
        let tid = era
            .get("default_body_template")
            .and_then(|v| v.as_str())
            .ok_or_else(|| Error::Msg(format!("era {era_id} missing default_body_template")))?;
        if !templates.contains_key(tid) {
            return Err(Error::Msg(format!(
                "era {era_id} default_body_template '{tid}' not found in body_templates/"
            )));
        }
    }

    // starting min <= max for templates
    for (tid, t) in &templates {
        let starting = t
            .get("starting")
            .ok_or_else(|| Error::Msg(format!("template {tid} missing starting")))?;
        for ch in ["health", "stamina", "hunger", "thirst", "fatigue"] {
            let mm = starting
                .get(ch)
                .ok_or_else(|| Error::Msg(format!("template {tid} missing starting.{ch}")))?;
            let min = mm
                .get("min")
                .and_then(|v| v.as_f64())
                .ok_or_else(|| Error::Msg(format!("template {tid} {ch}.min")))?;
            let max = mm
                .get("max")
                .and_then(|v| v.as_f64())
                .ok_or_else(|| Error::Msg(format!("template {tid} {ch}.max")))?;
            if min > max {
                return Err(Error::Msg(format!(
                    "template {tid} starting.{ch}: min {min} > max {max}"
                )));
            }
        }
    }

    println!(
        "  pack OK; eras={} skills={} occupations={} templates={} foods={} contexts={} resources={} recipes={} items={} animals={}",
        eras.len(),
        skills.len(),
        occupations.len(),
        templates.len(),
        foods.len(),
        contexts.len(),
        resources.len(),
        recipes.len(),
        items.len(),
        animals.len()
    );
    Ok(())
}

fn load_validator(path: &Path) -> Result<Validator> {
    let schema_val = load_strict_json(path)?;
    jsonschema::validator_for(&schema_val)
        .map_err(|e| Error::Msg(format!("schema {}: {e}", path.display())))
}

fn validate_schema(validator: &Validator, instance: &Value, path: &Path) -> Result<()> {
    let errors: Vec<String> = validator
        .iter_errors(instance)
        .map(|e| format!("{e}"))
        .collect();
    if !errors.is_empty() {
        return Err(Error::Msg(format!(
            "schema validation failed for {}: {}",
            path.display(),
            errors.join("; ")
        )));
    }
    Ok(())
}

/// Strict parse: reject // comments and non-JSON.
fn load_strict_json(path: &Path) -> Result<Value> {
    let text = fs::read_to_string(path)
        .map_err(|e| Error::Msg(format!("read {}: {e}", path.display())))?;
    if text.contains("//") {
        // Allow // only inside strings roughly: still ban file-level comments.
        // Heuristic: if // appears outside of JSON string context is hard;
        // design forbids // in content — reject any // in file for simplicity
        // unless it's only inside a string. Simple approach: reject raw // lines
        // and also `//` not preceded by : or in URL.
        if has_json_comment(&text) {
            return Err(Error::Msg(format!(
                "forbidden // comment-like content in {}",
                path.display()
            )));
        }
    }
    serde_json::from_str(&text)
        .map_err(|e| Error::Msg(format!("JSON parse {}: {e}", path.display())))
}

fn has_json_comment(text: &str) -> bool {
    // Strip string contents then look for //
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

fn load_object_dir<F>(dir: PathBuf, schema: &Validator, id_fn: F) -> Result<HashMap<String, Value>>
where
    F: Fn(&Value) -> Result<String>,
{
    let mut map = HashMap::new();
    if !dir.is_dir() {
        return Err(Error::Msg(format!("missing directory {}", dir.display())));
    }
    for entry in fs::read_dir(&dir).map_err(|e| Error::Msg(e.to_string()))? {
        let entry = entry.map_err(|e| Error::Msg(e.to_string()))?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let val = load_strict_json(&path)?;
        validate_schema(schema, &val, &path)?;
        let id = id_fn(&val)?;
        if map.insert(id.clone(), val).is_some() {
            return Err(Error::Msg(format!(
                "duplicate id {id} in {}",
                dir.display()
            )));
        }
    }
    Ok(map)
}

fn load_array_files(
    dir: PathBuf,
    schema: &Validator,
    id_key: &str,
) -> Result<HashMap<String, Value>> {
    let mut map = HashMap::new();
    if !dir.is_dir() {
        return Err(Error::Msg(format!("missing directory {}", dir.display())));
    }
    for entry in fs::read_dir(&dir).map_err(|e| Error::Msg(e.to_string()))? {
        let entry = entry.map_err(|e| Error::Msg(e.to_string()))?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let val = load_strict_json(&path)?;
        let arr = val.as_array().ok_or_else(|| {
            Error::Msg(format!(
                "{} must be a JSON array of records",
                path.display()
            ))
        })?;
        for (i, item) in arr.iter().enumerate() {
            validate_schema(schema, item, &path)
                .map_err(|e| Error::Msg(format!("{}[{i}]: {e}", path.display())))?;
            let id = item
                .get(id_key)
                .and_then(|v| v.as_str())
                .ok_or_else(|| Error::Msg(format!("{}[{i}] missing {id_key}", path.display())))?
                .to_string();
            if map.insert(id.clone(), item.clone()).is_some() {
                return Err(Error::Msg(format!(
                    "duplicate {id_key} {id} in {}",
                    path.display()
                )));
            }
        }
    }
    Ok(map)
}

fn detect_prereq_cycles(skills: &HashMap<String, Value>) -> Result<()> {
    // Build adj: skill -> prerequisites
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for (id, skill) in skills {
        let prereqs = skill
            .get("prerequisites")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        adj.insert(id.clone(), prereqs);
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Color {
        White,
        Gray,
        Black,
    }
    let mut color: HashMap<String, Color> =
        skills.keys().map(|k| (k.clone(), Color::White)).collect();

    fn dfs(
        u: &str,
        adj: &HashMap<String, Vec<String>>,
        color: &mut HashMap<String, Color>,
        stack: &mut Vec<String>,
    ) -> Result<()> {
        color.insert(u.to_string(), Color::Gray);
        stack.push(u.to_string());
        if let Some(neighbors) = adj.get(u) {
            for v in neighbors {
                match color.get(v).copied().unwrap_or(Color::White) {
                    Color::Gray => {
                        return Err(Error::Msg(format!(
                            "prerequisite cycle involving {v} (stack: {})",
                            stack.join(" -> ")
                        )));
                    }
                    Color::White => dfs(v, adj, color, stack)?,
                    Color::Black => {}
                }
            }
        }
        stack.pop();
        color.insert(u.to_string(), Color::Black);
        Ok(())
    }

    for id in skills.keys() {
        if color.get(id) == Some(&Color::White) {
            let mut stack = Vec::new();
            dfs(id, &adj, &mut color, &mut stack)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comment_detector_ignores_strings() {
        assert!(!has_json_comment(r#"{ "url": "https://example.com" }"#));
        assert!(has_json_comment("{\n  // bad\n  \"a\": 1\n}"));
    }
}

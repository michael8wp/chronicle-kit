//! Content pack load, validate, and browse.

use crate::error::ContentError;
use crate::graph::{check_closed_world, check_prereq_cycles};
use crate::types::{EraRecord, OccupationRecord, PackMeta, SkillRecord};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Loaded identity content: eras, skills, occupations.
#[derive(Debug, Clone)]
pub struct ContentPack {
    meta: PackMeta,
    eras: BTreeMap<String, EraRecord>,
    skills: BTreeMap<String, SkillRecord>,
    occupations: BTreeMap<String, OccupationRecord>,
}

impl ContentPack {
    /// Load `pack.json`, eras, skills, and occupations from a data directory.
    ///
    /// Expected layout (as in workspace `data/`):
    /// - `pack.json`
    /// - `eras/*.json` — one era object per file
    /// - `skills/*.json` — arrays of skill records
    /// - `occupations/*.json` — arrays of occupation records
    pub fn load_dir(path: impl AsRef<Path>) -> Result<Self, ContentError> {
        let root = path.as_ref();
        let meta: PackMeta = read_json_object(&root.join("pack.json"))?;

        let eras = load_object_map::<EraRecord, _>(&root.join("eras"), |e| e.id.clone())?;
        let skills = load_array_map::<SkillRecord, _>(&root.join("skills"), |s| s.id.clone())?;
        let occupations =
            load_array_map::<OccupationRecord, _>(&root.join("occupations"), |o| o.id.clone())?;

        let pack = Self {
            meta,
            eras,
            skills,
            occupations,
        };
        pack.validate()?;
        Ok(pack)
    }

    /// Re-run closed-world and DAG checks (also invoked by [`Self::load_dir`]).
    pub fn validate(&self) -> Result<(), ContentError> {
        if self.meta.content_version.is_empty() {
            return Err(ContentError::PackMeta {
                message: "content_version is empty".into(),
            });
        }
        for (id, era) in &self.eras {
            if era.id != *id {
                return Err(ContentError::Other(format!(
                    "era map key `{id}` != record.id `{}`",
                    era.id
                )));
            }
        }
        for (id, skill) in &self.skills {
            if skill.id != *id {
                return Err(ContentError::Other(format!(
                    "skill map key `{id}` != record.id `{}`",
                    skill.id
                )));
            }
            if !self.eras.contains_key(&skill.era) {
                return Err(ContentError::UnknownEra {
                    id: skill.era.clone(),
                });
            }
        }
        for (id, job) in &self.occupations {
            if job.id != *id {
                return Err(ContentError::Other(format!(
                    "occupation map key `{id}` != record.id `{}`",
                    job.id
                )));
            }
            if job.skill_ids.is_empty() {
                return Err(ContentError::Other(format!(
                    "occupation `{id}` has empty skill_ids"
                )));
            }
            if !self.eras.contains_key(&job.era) {
                return Err(ContentError::UnknownEra {
                    id: job.era.clone(),
                });
            }
        }
        check_closed_world(&self.skills, &self.occupations)?;
        check_prereq_cycles(&self.skills)?;
        Ok(())
    }

    /// Pack `content_version` from `pack.json`.
    pub fn content_version(&self) -> &str {
        &self.meta.content_version
    }

    /// All era ids (sorted).
    pub fn era_ids(&self) -> impl Iterator<Item = &str> {
        self.eras.keys().map(|s| s.as_str())
    }

    /// All skill ids (sorted).
    pub fn skill_ids(&self) -> impl Iterator<Item = &str> {
        self.skills.keys().map(|s| s.as_str())
    }

    /// Occupation ids for an era (sorted).
    pub fn occupation_ids_for_era<'a>(
        &'a self,
        era: &'a str,
    ) -> impl Iterator<Item = &'a str> + 'a {
        self.occupations
            .values()
            .filter(move |o| o.era == era)
            .map(|o| o.id.as_str())
    }

    /// Look up a skill by id.
    pub fn get_skill(&self, id: &str) -> Option<&SkillRecord> {
        self.skills.get(id)
    }

    /// Look up an occupation by id.
    pub fn get_occupation(&self, id: &str) -> Option<&OccupationRecord> {
        self.occupations.get(id)
    }

    /// Look up an era by id.
    pub fn get_era(&self, id: &str) -> Option<&EraRecord> {
        self.eras.get(id)
    }

    /// Number of skills (tests / metrics).
    pub fn skill_count(&self) -> usize {
        self.skills.len()
    }

    /// Number of occupations.
    pub fn occupation_count(&self) -> usize {
        self.occupations.len()
    }
}

fn read_json_object<T: DeserializeOwned>(path: &Path) -> Result<T, ContentError> {
    let text = fs::read_to_string(path).map_err(|source| ContentError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    reject_comments(path, &text)?;
    serde_json::from_str(&text).map_err(|e| ContentError::Parse {
        path: path.to_path_buf(),
        message: e.to_string(),
    })
}

fn reject_comments(path: &Path, text: &str) -> Result<(), ContentError> {
    if has_json_comment(text) {
        return Err(ContentError::Parse {
            path: path.to_path_buf(),
            message: "forbidden // comments in content JSON".into(),
        });
    }
    Ok(())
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

fn load_object_map<T, F>(dir: &Path, id_fn: F) -> Result<BTreeMap<String, T>, ContentError>
where
    T: DeserializeOwned,
    F: Fn(&T) -> String,
{
    let mut map = BTreeMap::new();
    if !dir.is_dir() {
        return Err(ContentError::Io {
            path: dir.to_path_buf(),
            source: std::io::Error::new(std::io::ErrorKind::NotFound, "directory missing"),
        });
    }
    for entry in fs::read_dir(dir).map_err(|source| ContentError::Io {
        path: dir.to_path_buf(),
        source,
    })? {
        let entry = entry.map_err(|source| ContentError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let record: T = read_json_object(&path)?;
        let id = id_fn(&record);
        if map.insert(id.clone(), record).is_some() {
            return Err(ContentError::DuplicateId { id });
        }
    }
    Ok(map)
}

fn load_array_map<T, F>(dir: &Path, id_fn: F) -> Result<BTreeMap<String, T>, ContentError>
where
    T: DeserializeOwned,
    F: Fn(&T) -> String,
{
    let mut map = BTreeMap::new();
    if !dir.is_dir() {
        return Err(ContentError::Io {
            path: dir.to_path_buf(),
            source: std::io::Error::new(std::io::ErrorKind::NotFound, "directory missing"),
        });
    }
    for entry in fs::read_dir(dir).map_err(|source| ContentError::Io {
        path: dir.to_path_buf(),
        source,
    })? {
        let entry = entry.map_err(|source| ContentError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|source| ContentError::Io {
            path: path.clone(),
            source,
        })?;
        reject_comments(&path, &text)?;
        let arr: Vec<T> = serde_json::from_str(&text).map_err(|e| ContentError::Parse {
            path: path.clone(),
            message: e.to_string(),
        })?;
        for record in arr {
            let id = id_fn(&record);
            if map.insert(id.clone(), record).is_some() {
                return Err(ContentError::DuplicateId { id });
            }
        }
    }
    Ok(map)
}

/// Workspace `data/` directory relative to this crate (`crates/era_skills` → `../../data`).
pub fn workspace_data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_workspace_data() {
        let dir = workspace_data_dir();
        let pack = ContentPack::load_dir(&dir).expect("load data");
        assert_eq!(pack.content_version(), "0.1.0");
        assert!(pack.get_era("NEO").is_some());
        assert_eq!(pack.skill_count(), 9);
        assert_eq!(pack.occupation_count(), 5);
        assert!(pack.get_skill("skill_early_plant_cultivation").is_some());
        assert!(pack.get_occupation("job_land_steward_generalist").is_some());
        let neo_jobs: Vec<_> = pack.occupation_ids_for_era("NEO").collect();
        assert_eq!(neo_jobs.len(), 5);
        // sorted
        let mut sorted = neo_jobs.clone();
        sorted.sort();
        assert_eq!(neo_jobs, sorted);
    }

    #[test]
    fn rejects_unknown_skill_ref() {
        // Build minimal invalid pack in memory via temp dir would be heavier;
        // closed-world is covered by validate_content tool + unit on graph.
        use crate::graph::check_closed_world;
        use crate::types::{OccupationRecord, Progression, SkillRecord};
        let mut skills = BTreeMap::new();
        skills.insert(
            "skill_a".into(),
            SkillRecord {
                id: "skill_a".into(),
                name: "A".into(),
                era: "NEO".into(),
                category: "other".into(),
                description: "d".into(),
                prerequisites: vec![],
                interlinks: vec![],
                progression: Progression {
                    basic: "b".into(),
                    intermediate: "i".into(),
                    advanced: "a".into(),
                },
                biome_tags: vec![],
                simulation: None,
                provenance: None,
            },
        );
        let mut occupations = BTreeMap::new();
        occupations.insert(
            "job_x".into(),
            OccupationRecord {
                id: "job_x".into(),
                era: "NEO".into(),
                name: "X".into(),
                skill_ids: vec!["skill_missing".into()],
                historical: "h".into(),
                tags: vec!["food".into()],
                category_code: None,
                subcategory_code: None,
            },
        );
        let err = check_closed_world(&skills, &occupations).unwrap_err();
        assert!(matches!(err, ContentError::UnknownSkill { .. }));
    }
}

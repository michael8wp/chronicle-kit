//! Graph integrity: closed-world refs and prerequisite cycles.

use crate::error::ContentError;
use crate::types::{OccupationRecord, SkillRecord};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Ensure occupation and skill references only known skill ids.
pub(crate) fn check_closed_world(
    skills: &BTreeMap<String, SkillRecord>,
    occupations: &BTreeMap<String, OccupationRecord>,
) -> Result<(), ContentError> {
    let skill_ids: HashSet<&str> = skills.keys().map(|s| s.as_str()).collect();

    for (job_id, job) in occupations {
        for sid in &job.skill_ids {
            if !skill_ids.contains(sid.as_str()) {
                return Err(ContentError::UnknownSkill {
                    id: sid.clone(),
                    context: format!("occupation `{job_id}` skill_ids"),
                });
            }
        }
        for sid in &job.apprentice_skill_ids {
            if !skill_ids.contains(sid.as_str()) {
                return Err(ContentError::UnknownSkill {
                    id: sid.clone(),
                    context: format!("occupation `{job_id}` apprentice_skill_ids"),
                });
            }
        }
    }

    for (sid, skill) in skills {
        for p in &skill.prerequisites {
            if !skill_ids.contains(p.as_str()) {
                return Err(ContentError::UnknownSkill {
                    id: p.clone(),
                    context: format!("skill `{sid}` prerequisites"),
                });
            }
        }
        for p in &skill.interlinks {
            if !skill_ids.contains(p.as_str()) {
                return Err(ContentError::UnknownSkill {
                    id: p.clone(),
                    context: format!("skill `{sid}` interlinks"),
                });
            }
        }
    }

    Ok(())
}

/// DFS cycle detection on prerequisite edges (skill → prereq).
pub(crate) fn check_prereq_cycles(
    skills: &BTreeMap<String, SkillRecord>,
) -> Result<(), ContentError> {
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
        skills: &BTreeMap<String, SkillRecord>,
        color: &mut HashMap<String, Color>,
    ) -> Result<(), ContentError> {
        color.insert(u.to_string(), Color::Gray);
        if let Some(skill) = skills.get(u) {
            for v in &skill.prerequisites {
                match color.get(v).copied().unwrap_or(Color::White) {
                    Color::Gray => {
                        return Err(ContentError::PrerequisiteCycle { id: v.clone() });
                    }
                    Color::White => dfs(v, skills, color)?,
                    Color::Black => {}
                }
            }
        }
        color.insert(u.to_string(), Color::Black);
        Ok(())
    }

    for id in skills.keys() {
        if color.get(id) == Some(&Color::White) {
            dfs(id, skills, &mut color)?;
        }
    }
    Ok(())
}

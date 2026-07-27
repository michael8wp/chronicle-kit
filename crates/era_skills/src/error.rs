//! Content load and validation errors.

use std::path::PathBuf;

/// Errors from loading or validating a content pack.
#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    /// Filesystem or I/O failure.
    #[error("io error at {path}: {source}")]
    Io {
        /// Path related to the error.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// JSON parse failure or forbidden comments.
    #[error("parse error at {path}: {message}")]
    Parse {
        /// File path.
        path: PathBuf,
        /// Human-readable message.
        message: String,
    },
    /// Duplicate id across content.
    #[error("duplicate id `{id}`")]
    DuplicateId {
        /// Conflicting id.
        id: String,
    },
    /// Referenced skill missing (closed-world).
    #[error("unknown skill `{id}` referenced from {context}")]
    UnknownSkill {
        /// Missing skill id.
        id: String,
        /// Where it was referenced.
        context: String,
    },
    /// Referenced era missing.
    #[error("unknown era `{id}`")]
    UnknownEra {
        /// Missing era id.
        id: String,
    },
    /// Prerequisite cycle in skill DAG.
    #[error("prerequisite cycle involving `{id}`")]
    PrerequisiteCycle {
        /// A skill on the cycle.
        id: String,
    },
    /// Pack meta missing or invalid.
    #[error("invalid pack meta: {message}")]
    PackMeta {
        /// Details.
        message: String,
    },
    /// Other validation failure.
    #[error("{0}")]
    Other(String),
}

/// Errors from deterministic identity mint.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MintError {
    /// Era id not in pack.
    #[error("unknown era `{id}`")]
    UnknownEra {
        /// Missing era.
        id: String,
    },
    /// No occupation passed filters.
    #[error("no eligible occupation for era `{era_id}` under constraints")]
    NoEligibleOccupation {
        /// Era that was requested.
        era_id: String,
    },
    /// Skill id missing from pack during closure.
    #[error("missing skill `{id}`")]
    MissingSkill {
        /// Missing skill.
        id: String,
    },
    /// Forbidden skill present on occupation or closure.
    #[error("forbidden skill `{id}`")]
    ForbiddenSkill {
        /// Skill id.
        id: String,
    },
    /// Required skill not present after closure (defensive).
    #[error("required skill missing from closure: `{id}`")]
    RequiredSkillMissing {
        /// Skill id.
        id: String,
    },
    /// Prerequisite cycle detected during mint (should be rare if pack validated).
    #[error("prerequisite cycle involving `{id}`")]
    Cycle {
        /// Skill on cycle.
        id: String,
    },
    /// `unassigned` mint cannot also force an occupation id.
    #[error("unassigned mint cannot set occupation_id")]
    UnassignedWithOccupation,
}

/// Errors from learning a new skill onto a living profile.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum LearnError {
    /// Skill id not in pack.
    #[error("unknown skill `{id}`")]
    UnknownSkill {
        /// Missing skill.
        id: String,
    },
    /// Profile already has the skill.
    #[error("already knows `{id}`")]
    AlreadyKnown {
        /// Skill id.
        id: String,
    },
    /// One or more prerequisites missing from the learner sheet.
    #[error("missing prerequisites for `{id}`: {missing:?}")]
    MissingPrerequisites {
        /// Target skill.
        id: String,
        /// Prereq skill ids not on the profile.
        missing: Vec<String>,
    },
    /// Mentor required / used but does not know the skill.
    #[error("mentor does not know `{id}`")]
    MentorLacksSkill {
        /// Skill id.
        id: String,
    },
    /// Mentor required but not provided.
    #[error("mentor required to learn `{id}`")]
    MentorRequired {
        /// Skill id.
        id: String,
    },
}

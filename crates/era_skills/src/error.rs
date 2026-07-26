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

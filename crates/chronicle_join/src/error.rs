//! Join-layer errors.

/// Errors loading templates/foods or spawning.
#[derive(Debug, thiserror::Error)]
pub enum JoinError {
    /// Filesystem failure.
    #[error("io error at {path}: {source}")]
    Io {
        /// Path.
        path: std::path::PathBuf,
        /// Source error.
        #[source]
        source: std::io::Error,
    },
    /// JSON parse / comment rejection.
    #[error("parse error at {path}: {message}")]
    Parse {
        /// Path.
        path: std::path::PathBuf,
        /// Message.
        message: String,
    },
    /// Unknown body template id.
    #[error("unknown body template `{id}`")]
    UnknownTemplate {
        /// Template id.
        id: String,
    },
    /// Unknown food id.
    #[error("unknown food `{id}`")]
    UnknownFood {
        /// Food id.
        id: String,
    },
    /// Unknown context id.
    #[error("unknown context `{id}`")]
    UnknownContext {
        /// Context id.
        id: String,
    },
    /// Duplicate id while loading.
    #[error("duplicate id `{id}`")]
    DuplicateId {
        /// Id.
        id: String,
    },
    /// Other.
    #[error("{0}")]
    Other(String),
}

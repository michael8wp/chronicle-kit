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
    /// Unknown resource id.
    #[error("unknown resource `{id}`")]
    UnknownResource {
        /// Resource id.
        id: String,
    },
    /// Unknown recipe id.
    #[error("unknown recipe `{id}`")]
    UnknownRecipe {
        /// Recipe id.
        id: String,
    },
    /// Unknown item class id.
    #[error("unknown item class `{id}`")]
    UnknownItemClass {
        /// Item class id.
        id: String,
    },
    /// Not enough resource stock.
    #[error("insufficient `{id}`: need {need}, have {have}")]
    InsufficientResource {
        /// Resource id.
        id: String,
        /// Required amount.
        need: u64,
        /// Available amount.
        have: u64,
    },
    /// Not enough currency.
    #[error("insufficient currency `{id}`: need {need}, have {have}")]
    InsufficientCurrency {
        /// Currency id.
        id: String,
        /// Required amount.
        need: u64,
        /// Available amount.
        have: u64,
    },
    /// Craft skill / rank gate failed.
    #[error("craft skills unmet for recipe `{recipe}`: missing {missing:?}")]
    CraftSkillsUnmet {
        /// Recipe id.
        recipe: String,
        /// Missing skill ids.
        missing: Vec<String>,
    },
    /// Other.
    #[error("{0}")]
    Other(String),
}

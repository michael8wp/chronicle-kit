//! Runtime vitals errors.

/// Errors from applying actions or ticking a body.
#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum VitalError {
    /// Body is not alive; no further apply/tick.
    #[error("body is dead")]
    Dead,
    /// Action parameters invalid (e.g. negative damage).
    #[error("invalid action: {0}")]
    InvalidAction(String),
}

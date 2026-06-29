//! Core error taxonomy.

use stakegate_types::InvalidInput;
use thiserror::Error;

/// A failure from an outbound port (store, bus).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PortError {
    /// Backend temporarily unavailable.
    #[error("backend unavailable: {0}")]
    Unavailable(String),
    /// Operation timed out.
    #[error("operation timed out")]
    Timeout,
    /// Entity not found.
    #[error("not found")]
    NotFound,
    /// Internal backend fault.
    #[error("internal: {0}")]
    Internal(String),
}

impl PortError {
    /// Whether a retry could plausibly succeed.
    #[must_use]
    pub const fn is_retryable(&self) -> bool {
        matches!(self, PortError::Unavailable(_) | PortError::Timeout)
    }
}

/// Top-level core error.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CoreError {
    /// A domain value failed validation.
    #[error(transparent)]
    Invalid(#[from] InvalidInput),
    /// A port failed.
    #[error(transparent)]
    Port(#[from] PortError),
    /// Validator not accepting stake (paused/jailed/exited).
    #[error("validator not accepting stake")]
    NotAcceptingStake,
    /// Undelegation exceeded the active position.
    #[error("insufficient stake to undelegate")]
    InsufficientStake,
    /// Command rate exceeded.
    #[error("rate limited")]
    Throttled,
}

impl CoreError {
    /// Stable wire code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            CoreError::Invalid(e) => e.code(),
            CoreError::Port(_) => "port_error",
            CoreError::NotAcceptingStake => "not_accepting_stake",
            CoreError::InsufficientStake => "insufficient_stake",
            CoreError::Throttled => "throttled",
        }
    }
}

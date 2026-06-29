//! Validation errors for constructing domain values.

use thiserror::Error;

/// An invalid staking input rejected at construction.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InvalidInput {
    /// A validator label was empty or too long.
    #[error("validator label must be 1..={max} bytes")]
    InvalidLabel {
        /// The maximum label length.
        max: usize,
    },
    /// A delegator identifier was empty or too long.
    #[error("delegator id must be 1..={max} bytes")]
    InvalidDelegator {
        /// The maximum delegator-id length.
        max: usize,
    },
    /// A commission basis-points value exceeded 10000 (100%).
    #[error("commission {bps} bps exceeds 100% ({max} bps)")]
    BadCommission {
        /// Requested commission.
        bps: u32,
        /// Maximum allowed (10000).
        max: u32,
    },
    /// A stake amount was zero.
    #[error("stake amount must be non-zero")]
    ZeroStake,
    /// Insufficient stake for undelegation.
    #[error("insufficient stake: have {have}, requested {want}")]
    InsufficientStake {
        /// Current stake.
        have: u128,
        /// Requested withdrawal.
        want: u128,
    },
    /// Uptime out of 0..=10000 bps range.
    #[error("uptime {bps} bps out of range (0..=10000)")]
    BadUptime {
        /// Requested uptime bps.
        bps: u32,
    },
}

impl InvalidInput {
    /// A stable, machine-readable code for this error.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            InvalidInput::InvalidLabel { .. } => "invalid_label",
            InvalidInput::InvalidDelegator { .. } => "invalid_delegator",
            InvalidInput::BadCommission { .. } => "bad_commission",
            InvalidInput::ZeroStake => "zero_stake",
            InvalidInput::InsufficientStake { .. } => "insufficient_stake",
            InvalidInput::BadUptime { .. } => "bad_uptime",
        }
    }
}

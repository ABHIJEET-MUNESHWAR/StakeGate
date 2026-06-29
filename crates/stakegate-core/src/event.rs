//! Domain events for the event-sourced audit trail (CQRS write side).

use serde::{Deserialize, Serialize};
use stakegate_types::{DelegationId, ValidatorId};

/// An immutable fact emitted by the engine. The audit log is the source of truth.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum StakeEvent {
    /// A validator was registered.
    ValidatorRegistered {
        /// Validator id.
        validator: ValidatorId,
        /// Chain code.
        chain: &'static str,
        /// Commission bps.
        commission: u32,
    },
    /// Stake was delegated.
    Delegated {
        /// Validator.
        validator: ValidatorId,
        /// Delegation.
        delegation: DelegationId,
        /// Amount.
        amount: u128,
    },
    /// Stake was undelegated.
    Undelegated {
        /// Delegation.
        delegation: DelegationId,
        /// Amount returned.
        amount: u128,
    },
    /// An epoch's rewards were distributed.
    RewardsDistributed {
        /// Validator.
        validator: ValidatorId,
        /// Epoch number.
        epoch: u64,
        /// Net distributed.
        net: u128,
    },
    /// A validator was jailed for an SLA breach.
    Jailed {
        /// Validator.
        validator: ValidatorId,
        /// Uptime bps observed.
        uptime: u32,
    },
}

impl StakeEvent {
    /// Stable wire code for the event kind.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            StakeEvent::ValidatorRegistered { .. } => "validator_registered",
            StakeEvent::Delegated { .. } => "delegated",
            StakeEvent::Undelegated { .. } => "undelegated",
            StakeEvent::RewardsDistributed { .. } => "rewards_distributed",
            StakeEvent::Jailed { .. } => "jailed",
        }
    }
}

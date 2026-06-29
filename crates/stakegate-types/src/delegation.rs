//! Delegation, reward-epoch, SLA, and aggregate-stats value objects.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::InvalidInput;
use crate::ids::{Bps, DelegationId, DelegatorId, ValidatorId};

/// A delegator's active stake position with a validator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delegation {
    /// Identity.
    pub id: DelegationId,
    /// Target validator.
    pub validator: ValidatorId,
    /// Who delegated.
    pub delegator: DelegatorId,
    /// Active staked amount (base units).
    pub amount: u128,
    /// Rewards accrued and not yet withdrawn.
    pub accrued_rewards: u128,
    /// Created.
    pub created_at: DateTime<Utc>,
}

impl Delegation {
    /// Create a delegation, rejecting zero stake.
    ///
    /// # Errors
    /// [`InvalidInput::ZeroStake`] if `amount == 0`.
    pub fn new(
        validator: ValidatorId,
        delegator: DelegatorId,
        amount: u128,
        now: DateTime<Utc>,
    ) -> Result<Self, InvalidInput> {
        if amount == 0 {
            return Err(InvalidInput::ZeroStake);
        }
        Ok(Delegation {
            id: DelegationId::new(),
            validator,
            delegator,
            amount,
            accrued_rewards: 0,
            created_at: now,
        })
    }
}

/// A finalized reward epoch for a validator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RewardEpoch {
    /// Epoch number.
    pub epoch: u64,
    /// Gross rewards minted to the validator for the epoch.
    pub gross: u128,
    /// Commission withheld by the operator.
    pub commission: u128,
    /// Net distributed to delegators.
    pub net: u128,
    /// SLA uptime applied (bps).
    pub uptime: Bps,
}

/// An SLA observation for a validator over an epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlaReport {
    /// Validator.
    pub validator: ValidatorId,
    /// Uptime in bps.
    pub uptime: Bps,
    /// Whether this breached the jailing floor.
    pub breached: bool,
}

/// Aggregate operational statistics for the read model.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StakeStats {
    /// Total validators.
    pub validators: u64,
    /// Total delegations.
    pub delegations: u64,
    /// Total active stake across all validators.
    pub total_stake: u128,
    /// Total rewards distributed.
    pub rewards: u128,
    /// Jailed validators.
    pub jailed: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delegation_rejects_zero() {
        let v = ValidatorId::new();
        let d = DelegatorId::new("alice").unwrap();
        assert!(Delegation::new(v, d.clone(), 0, Utc::now()).is_err());
        assert!(Delegation::new(v, d, 100, Utc::now()).is_ok());
    }

    #[test]
    fn bps_apply_truncates() {
        assert_eq!(Bps::new(500).apply(1000), 50);
        assert_eq!(Bps::new(10001).value(), 10000);
    }
}

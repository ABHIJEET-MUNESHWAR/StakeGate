//! Validator aggregate: identity, chain, commission, SLA, and stake totals.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::InvalidInput;
use crate::ids::{Bps, Chain, ValidatorId};

const MAX_LABEL_LEN: usize = 128;

/// Operational status of a validator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidatorStatus {
    /// Accepting delegations and producing.
    Active,
    /// Temporarily paused; no new delegations.
    Paused,
    /// Jailed for SLA breach; rewards withheld.
    Jailed,
    /// Permanently exited.
    Exited,
}

impl ValidatorStatus {
    /// Stable wire code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            ValidatorStatus::Active => "active",
            ValidatorStatus::Paused => "paused",
            ValidatorStatus::Jailed => "jailed",
            ValidatorStatus::Exited => "exited",
        }
    }
}

/// A staking validator across one chain, tracking commission, SLA, and stake.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Validator {
    /// Identity.
    pub id: ValidatorId,
    /// Human label.
    pub label: String,
    /// Chain it runs on.
    pub chain: Chain,
    /// Operator commission in basis points.
    pub commission: Bps,
    /// Last recorded uptime (bps of an epoch).
    pub uptime: Bps,
    /// Total active stake (base units).
    pub total_stake: u128,
    /// Lifetime rewards distributed.
    pub lifetime_rewards: u128,
    /// Status.
    pub status: ValidatorStatus,
    /// Creation time.
    pub created_at: DateTime<Utc>,
}

impl Validator {
    /// Build a validator, validating label and commission.
    ///
    /// # Errors
    /// [`InvalidInput::InvalidLabel`] / [`InvalidInput::BadCommission`].
    pub fn new(
        label: impl Into<String>,
        chain: Chain,
        commission_bps: u32,
        now: DateTime<Utc>,
    ) -> Result<Self, InvalidInput> {
        let label = label.into();
        if label.is_empty() || label.len() > MAX_LABEL_LEN {
            return Err(InvalidInput::InvalidLabel { max: MAX_LABEL_LEN });
        }
        if commission_bps > Bps::FULL {
            return Err(InvalidInput::BadCommission {
                bps: commission_bps,
                max: Bps::FULL,
            });
        }
        Ok(Validator {
            id: ValidatorId::new(),
            label,
            chain,
            commission: Bps::new(commission_bps),
            uptime: Bps::new(Bps::FULL),
            total_stake: 0,
            lifetime_rewards: 0,
            status: ValidatorStatus::Active,
            created_at: now,
        })
    }

    /// Whether the validator can accept new delegations.
    #[must_use]
    pub fn accepts_stake(&self) -> bool {
        matches!(self.status, ValidatorStatus::Active)
    }
}

//! Anti-corruption GraphQL DTOs.

use async_graphql::SimpleObject;
use stakegate_types::{Delegation, StakeStats, Validator};

/// Validator view.
#[derive(SimpleObject)]
pub struct ValidatorView {
    /// Validator id.
    pub id: String,
    /// Label.
    pub label: String,
    /// Chain code.
    pub chain: String,
    /// Commission bps.
    pub commission: u32,
    /// Last uptime bps.
    pub uptime: u32,
    /// Total stake (string; avoids u128 overflow).
    pub total_stake: String,
    /// Lifetime rewards (string).
    pub lifetime_rewards: String,
    /// Status code.
    pub status: String,
}

impl From<Validator> for ValidatorView {
    fn from(v: Validator) -> Self {
        ValidatorView {
            id: v.id.to_string(),
            label: v.label,
            chain: v.chain.code().to_string(),
            commission: v.commission.value(),
            uptime: v.uptime.value(),
            total_stake: v.total_stake.to_string(),
            lifetime_rewards: v.lifetime_rewards.to_string(),
            status: v.status.code().to_string(),
        }
    }
}

/// Delegation view.
#[derive(SimpleObject)]
pub struct DelegationView {
    /// Delegation id.
    pub id: String,
    /// Validator id.
    pub validator: String,
    /// Delegator id.
    pub delegator: String,
    /// Active stake (string).
    pub amount: String,
    /// Accrued rewards (string).
    pub accrued_rewards: String,
}

impl From<Delegation> for DelegationView {
    fn from(d: Delegation) -> Self {
        DelegationView {
            id: d.id.to_string(),
            validator: d.validator.to_string(),
            delegator: d.delegator.to_string(),
            amount: d.amount.to_string(),
            accrued_rewards: d.accrued_rewards.to_string(),
        }
    }
}

/// Stats view.
#[derive(SimpleObject)]
pub struct StatsView {
    /// Validator count.
    pub validators: u64,
    /// Delegation count.
    pub delegations: u64,
    /// Total stake (string).
    pub total_stake: String,
    /// Total rewards (string).
    pub rewards: String,
    /// Jailed validators.
    pub jailed: u64,
}

impl From<StakeStats> for StatsView {
    fn from(s: StakeStats) -> Self {
        StatsView {
            validators: s.validators,
            delegations: s.delegations,
            total_stake: s.total_stake.to_string(),
            rewards: s.rewards.to_string(),
            jailed: s.jailed,
        }
    }
}

/// Reward-epoch view.
#[derive(SimpleObject)]
pub struct RewardView {
    /// Epoch.
    pub epoch: u64,
    /// Gross (string).
    pub gross: String,
    /// Commission withheld (string).
    pub commission: String,
    /// Net distributed (string).
    pub net: String,
}

/// Advisory view.
#[derive(SimpleObject)]
pub struct AdviceView {
    /// Yield band code.
    pub band: String,
    /// Effective net APR bps.
    pub net_apr_bps: u32,
    /// Summary.
    pub summary: String,
    /// Recommended action.
    pub action: String,
}

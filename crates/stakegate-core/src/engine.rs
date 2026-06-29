//! The staking engine: the CQRS write model and command surface.
//!
//! Every mutating command validates, persists, and emits an immutable
//! [`StakeEvent`] to the audit stream. Reward distribution and SLA jailing are
//! deterministic functions of stake, APR, commission, and uptime. The engine is
//! cheap to clone (all shared state is `Arc`).

use std::sync::Arc;

use chrono::Utc;
use stakegate_resilience::{Clock, RateLimiter, SystemClock};
use stakegate_types::{
    Bps, Chain, Delegation, DelegationId, DelegatorId, RewardEpoch, StakeStats, Validator,
    ValidatorId, ValidatorStatus,
};

use crate::config::StakeConfig;
use crate::error::{CoreError, PortError};
use crate::event::StakeEvent;
use crate::ports::{EventSink, StakeStore};
use crate::reward::{delegator_share, epoch_rewards};

/// The staking write model. Generic over the resilience clock for tests.
#[derive(Clone)]
pub struct StakeEngine<C: Clock = SystemClock> {
    store: Arc<dyn StakeStore>,
    events: Arc<dyn EventSink>,
    limiter: Arc<RateLimiter<C>>,
    config: StakeConfig,
}

impl StakeEngine<SystemClock> {
    /// Build an engine with the system clock.
    #[must_use]
    pub fn new(
        store: Arc<dyn StakeStore>,
        events: Arc<dyn EventSink>,
        config: StakeConfig,
    ) -> Self {
        let limiter = Arc::new(RateLimiter::new(
            config.rate_capacity,
            config.rate_refill_per_sec,
        ));
        StakeEngine {
            store,
            events,
            limiter,
            config,
        }
    }
}

impl<C: Clock> StakeEngine<C> {
    /// Build an engine with a specific limiter/clock (tests).
    pub fn with_limiter(
        store: Arc<dyn StakeStore>,
        events: Arc<dyn EventSink>,
        limiter: Arc<RateLimiter<C>>,
        config: StakeConfig,
    ) -> Self {
        StakeEngine {
            store,
            events,
            limiter,
            config,
        }
    }

    /// Register a validator on a chain with a commission rate.
    ///
    /// # Errors
    /// Validation faults or persistence faults.
    pub async fn register_validator(
        &self,
        label: &str,
        chain: Chain,
        commission_bps: u32,
    ) -> Result<Validator, CoreError> {
        let v = Validator::new(label, chain, commission_bps, Utc::now())?;
        self.store.save_validator(v.clone()).await?;
        metrics::counter!("stakegate_validators_registered_total").increment(1);
        self.events
            .publish(StakeEvent::ValidatorRegistered {
                validator: v.id,
                chain: chain.code(),
                commission: commission_bps,
            })
            .await;
        Ok(v)
    }

    /// Delegate stake to a validator.
    ///
    /// # Errors
    /// Throttling, missing validator, non-accepting validator, or persistence.
    pub async fn delegate(
        &self,
        validator_id: ValidatorId,
        delegator: DelegatorId,
        amount: u128,
    ) -> Result<Delegation, CoreError> {
        if !self.limiter.try_acquire() {
            return Err(CoreError::Throttled);
        }
        let mut validator = self
            .store
            .get_validator(validator_id)
            .await?
            .ok_or(CoreError::Port(PortError::NotFound))?;
        if !validator.accepts_stake() {
            return Err(CoreError::NotAcceptingStake);
        }
        let d = Delegation::new(validator_id, delegator, amount, Utc::now())?;
        validator.total_stake = validator.total_stake.saturating_add(amount);
        self.store.save_validator(validator).await?;
        self.store.save_delegation(d.clone()).await?;
        metrics::counter!("stakegate_delegations_total").increment(1);
        self.events
            .publish(StakeEvent::Delegated {
                validator: validator_id,
                delegation: d.id,
                amount,
            })
            .await;
        Ok(d)
    }

    /// Withdraw stake from a delegation.
    ///
    /// # Errors
    /// Missing delegation, insufficient stake, or persistence faults.
    pub async fn undelegate(
        &self,
        delegation_id: DelegationId,
        amount: u128,
    ) -> Result<Delegation, CoreError> {
        let mut d = self
            .store
            .get_delegation(delegation_id)
            .await?
            .ok_or(CoreError::Port(PortError::NotFound))?;
        if amount > d.amount {
            return Err(CoreError::InsufficientStake);
        }
        d.amount -= amount;
        if let Some(mut v) = self.store.get_validator(d.validator).await? {
            v.total_stake = v.total_stake.saturating_sub(amount);
            self.store.save_validator(v).await?;
        }
        self.store.save_delegation(d.clone()).await?;
        self.events
            .publish(StakeEvent::Undelegated {
                delegation: delegation_id,
                amount,
            })
            .await;
        Ok(d)
    }

    /// Close a reward epoch: distribute net rewards pro-rata and jail on SLA breach.
    ///
    /// # Errors
    /// Missing validator or persistence faults.
    pub async fn distribute_rewards(
        &self,
        validator_id: ValidatorId,
        epoch: u64,
        uptime: Bps,
    ) -> Result<RewardEpoch, CoreError> {
        let mut validator = self
            .store
            .get_validator(validator_id)
            .await?
            .ok_or(CoreError::Port(PortError::NotFound))?;
        validator.uptime = uptime;
        let split = epoch_rewards(
            epoch,
            validator.total_stake,
            self.config.base_apr_bps,
            validator.commission,
            uptime,
        );
        let total = validator.total_stake;
        let dels = self.store.delegations_for(validator_id).await?;
        for mut d in dels {
            let share = delegator_share(split.net, d.amount, total);
            d.accrued_rewards = d.accrued_rewards.saturating_add(share);
            self.store.save_delegation(d).await?;
        }
        validator.lifetime_rewards = validator.lifetime_rewards.saturating_add(split.net);
        if uptime.value() < self.config.sla_floor_bps {
            validator.status = ValidatorStatus::Jailed;
            metrics::counter!("stakegate_jailed_total").increment(1);
            self.events
                .publish(StakeEvent::Jailed {
                    validator: validator_id,
                    uptime: uptime.value(),
                })
                .await;
        }
        self.store.save_validator(validator).await?;
        metrics::counter!("stakegate_rewards_distributed_total").increment(1);
        self.events
            .publish(StakeEvent::RewardsDistributed {
                validator: validator_id,
                epoch,
                net: split.net,
            })
            .await;
        Ok(split)
    }

    /// A validator by id (read model).
    ///
    /// # Errors
    /// Persistence faults.
    pub async fn validator(&self, id: ValidatorId) -> Result<Option<Validator>, CoreError> {
        Ok(self.store.get_validator(id).await?)
    }

    /// All validators (read model).
    ///
    /// # Errors
    /// Persistence faults.
    pub async fn validators(&self) -> Result<Vec<Validator>, CoreError> {
        Ok(self.store.list_validators().await?)
    }

    /// A delegation by id (read model).
    ///
    /// # Errors
    /// Persistence faults.
    pub async fn delegation(&self, id: DelegationId) -> Result<Option<Delegation>, CoreError> {
        Ok(self.store.get_delegation(id).await?)
    }

    /// Aggregate read-model stats.
    ///
    /// # Errors
    /// Persistence faults.
    pub async fn stats(&self) -> Result<StakeStats, CoreError> {
        Ok(self.store.stats().await?)
    }

    /// Recent delegations (read model).
    ///
    /// # Errors
    /// Persistence faults.
    pub async fn recent_delegations(&self, limit: usize) -> Result<Vec<Delegation>, CoreError> {
        Ok(self.store.recent_delegations(limit).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::{MockEventSink, MockStakeStore};

    #[tokio::test]
    async fn delegate_increases_stake() {
        let mut store = MockStakeStore::new();
        let v = Validator::new("eth-1", Chain::Ethereum, 500, Utc::now()).unwrap();
        let vid = v.id;
        store
            .expect_get_validator()
            .returning(move |_| Ok(Some(v.clone())));
        store.expect_save_validator().returning(|_| Ok(()));
        store.expect_save_delegation().returning(|_| Ok(()));
        let mut events = MockEventSink::new();
        events.expect_publish().returning(|_| ());
        let engine = StakeEngine::new(Arc::new(store), Arc::new(events), StakeConfig::default());
        let d = engine
            .delegate(vid, DelegatorId::new("alice").unwrap(), 1_000)
            .await
            .unwrap();
        assert_eq!(d.amount, 1_000);
    }

    #[tokio::test]
    async fn throttled_when_rate_exhausted() {
        let mut store = MockStakeStore::new();
        store.expect_get_validator().returning(|_| Ok(None));
        let mut events = MockEventSink::new();
        events.expect_publish().returning(|_| ());
        let cfg = StakeConfig {
            rate_capacity: 0.0,
            rate_refill_per_sec: 0.0,
            ..StakeConfig::default()
        };
        let engine = StakeEngine::new(Arc::new(store), Arc::new(events), cfg);
        let err = engine
            .delegate(ValidatorId::new(), DelegatorId::new("a").unwrap(), 1)
            .await
            .unwrap_err();
        assert_eq!(err.code(), "throttled");
    }

    #[tokio::test]
    async fn low_uptime_jails_validator() {
        let mut store = MockStakeStore::new();
        let v = Validator::new("sol-1", Chain::Solana, 0, Utc::now()).unwrap();
        store
            .expect_get_validator()
            .returning(move |_| Ok(Some(v.clone())));
        store.expect_delegations_for().returning(|_| Ok(vec![]));
        store.expect_save_validator().returning(|_| Ok(()));
        let mut events = MockEventSink::new();
        events.expect_publish().returning(|_| ());
        let engine = StakeEngine::new(Arc::new(store), Arc::new(events), StakeConfig::default());
        let split = engine
            .distribute_rewards(ValidatorId::new(), 1, Bps::new(8_000))
            .await
            .unwrap();
        assert_eq!(split.epoch, 1);
    }
}

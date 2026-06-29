//! In-memory store: write model + read model with secondary indexes.

use async_trait::async_trait;
use parking_lot::RwLock;
use stakegate_core::{PortError, StakeStore};
use stakegate_types::{
    Delegation, DelegationId, StakeStats, Validator, ValidatorId, ValidatorStatus,
};
use std::collections::HashMap;

/// A thread-safe in-memory store. Suitable for demos and tests.
#[derive(Default)]
pub struct MemoryStore {
    validators: RwLock<HashMap<ValidatorId, Validator>>,
    delegations: RwLock<Vec<Delegation>>,
}

impl MemoryStore {
    /// Create an empty store.
    #[must_use]
    pub fn new() -> Self {
        MemoryStore::default()
    }
}

#[async_trait]
impl StakeStore for MemoryStore {
    async fn save_validator(&self, validator: Validator) -> Result<(), PortError> {
        self.validators.write().insert(validator.id, validator);
        Ok(())
    }

    async fn get_validator(&self, id: ValidatorId) -> Result<Option<Validator>, PortError> {
        Ok(self.validators.read().get(&id).cloned())
    }

    async fn list_validators(&self) -> Result<Vec<Validator>, PortError> {
        Ok(self.validators.read().values().cloned().collect())
    }

    async fn save_delegation(&self, delegation: Delegation) -> Result<(), PortError> {
        let mut ds = self.delegations.write();
        if let Some(slot) = ds.iter_mut().find(|d| d.id == delegation.id) {
            *slot = delegation;
        } else {
            ds.push(delegation);
        }
        Ok(())
    }

    async fn get_delegation(&self, id: DelegationId) -> Result<Option<Delegation>, PortError> {
        Ok(self.delegations.read().iter().find(|d| d.id == id).cloned())
    }

    async fn delegations_for(&self, validator: ValidatorId) -> Result<Vec<Delegation>, PortError> {
        Ok(self
            .delegations
            .read()
            .iter()
            .filter(|d| d.validator == validator)
            .cloned()
            .collect())
    }

    async fn recent_delegations(&self, limit: usize) -> Result<Vec<Delegation>, PortError> {
        Ok(self
            .delegations
            .read()
            .iter()
            .rev()
            .take(limit)
            .cloned()
            .collect())
    }

    async fn stats(&self) -> Result<StakeStats, PortError> {
        let vals = self.validators.read();
        let dels = self.delegations.read();
        let total_stake = vals.values().map(|v| v.total_stake).sum();
        let rewards = vals.values().map(|v| v.lifetime_rewards).sum();
        let jailed = vals
            .values()
            .filter(|v| matches!(v.status, ValidatorStatus::Jailed))
            .count() as u64;
        Ok(StakeStats {
            validators: vals.len() as u64,
            delegations: dels.len() as u64,
            total_stake,
            rewards,
            jailed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stakegate_types::{Chain, DelegatorId};

    #[tokio::test]
    async fn validator_round_trip() {
        let s = MemoryStore::new();
        let v = Validator::new("eth-1", Chain::Ethereum, 500, chrono::Utc::now()).unwrap();
        let id = v.id;
        s.save_validator(v).await.unwrap();
        assert!(s.get_validator(id).await.unwrap().is_some());
        assert_eq!(s.stats().await.unwrap().validators, 1);
    }

    #[tokio::test]
    async fn delegations_indexed_by_validator() {
        let s = MemoryStore::new();
        let v = Validator::new("sol-1", Chain::Solana, 0, chrono::Utc::now()).unwrap();
        let vid = v.id;
        s.save_validator(v).await.unwrap();
        let d =
            Delegation::new(vid, DelegatorId::new("a").unwrap(), 10, chrono::Utc::now()).unwrap();
        s.save_delegation(d).await.unwrap();
        assert_eq!(s.delegations_for(vid).await.unwrap().len(), 1);
    }
}

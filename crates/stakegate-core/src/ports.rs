//! Hexagonal ports: outbound interfaces the engine depends on.

use async_trait::async_trait;
use futures::stream::BoxStream;
use stakegate_types::{Delegation, DelegationId, StakeStats, Validator, ValidatorId};

use crate::error::PortError;
use crate::event::StakeEvent;

/// Persistence port for validators and delegations (write + read model).
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait StakeStore: Send + Sync + 'static {
    /// Persist a new (or updated) validator.
    async fn save_validator(&self, validator: Validator) -> Result<(), PortError>;
    /// Load a validator by id.
    async fn get_validator(&self, id: ValidatorId) -> Result<Option<Validator>, PortError>;
    /// All validators (read model).
    async fn list_validators(&self) -> Result<Vec<Validator>, PortError>;
    /// Persist a delegation (insert or update).
    async fn save_delegation(&self, delegation: Delegation) -> Result<(), PortError>;
    /// Load a delegation by id.
    async fn get_delegation(&self, id: DelegationId) -> Result<Option<Delegation>, PortError>;
    /// Active delegations for a validator.
    async fn delegations_for(&self, validator: ValidatorId) -> Result<Vec<Delegation>, PortError>;
    /// Recent delegations, newest first.
    async fn recent_delegations(&self, limit: usize) -> Result<Vec<Delegation>, PortError>;
    /// Aggregate stats for the read model.
    async fn stats(&self) -> Result<StakeStats, PortError>;
}

/// Outbound event sink for the audit/event stream.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait EventSink: Send + Sync + 'static {
    /// Publish a domain event.
    async fn publish(&self, event: StakeEvent);
}

/// A live subscribable event stream for the API subscription resolver.
pub trait StakeEventStream: Send + Sync + 'static {
    /// Subscribe to all future events.
    fn subscribe(&self) -> BoxStream<'static, StakeEvent>;
}

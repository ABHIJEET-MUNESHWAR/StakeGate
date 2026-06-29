//! # stakegate-types
//!
//! Pure domain types for the StakeGate multi-chain staking platform. No I/O, no
//! async — just validated newtypes and value objects whose invariants are
//! enforced at construction so an illegal state cannot be represented.

#![forbid(unsafe_code)]

mod delegation;
mod error;
mod ids;
mod validator;

pub use delegation::{Delegation, RewardEpoch, SlaReport, StakeStats};
pub use error::InvalidInput;
pub use ids::{Bps, Chain, DelegationId, DelegatorId, ValidatorId};
pub use validator::{Validator, ValidatorStatus};

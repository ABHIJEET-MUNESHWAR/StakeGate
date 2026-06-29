//! # stakegate-core
//!
//! The staking domain core: a multi-chain staking engine with an event-sourced
//! CQRS write model, deterministic reward accounting, SLA jailing, and
//! hexagonal ports. No web/db framework dependencies — adapters live in
//! `stakegate-infra`.

#![forbid(unsafe_code)]

mod config;
mod engine;
mod error;
mod event;
mod ports;
mod reward;

pub use config::StakeConfig;
pub use engine::StakeEngine;
pub use error::{CoreError, PortError};
pub use event::StakeEvent;
pub use ports::{EventSink, StakeEventStream, StakeStore};
pub use reward::{delegator_share, epoch_rewards, BPS_DENOM, EPOCHS_PER_YEAR};

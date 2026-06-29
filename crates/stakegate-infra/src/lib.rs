//! # stakegate-infra
//!
//! Concrete adapters implementing the core ports: an in-memory store, a Tokio
//! broadcast event bus, an optional chain-partitioned Postgres store (feature
//! `postgres`), and a deterministic multi-chain fleet generator for demos/tests.

#![forbid(unsafe_code)]

mod bus;
mod gen;
#[cfg(feature = "postgres")]
mod pg;
mod store;

pub use bus::BroadcastBus;
pub use gen::{fleet, PlannedValidator};
#[cfg(feature = "postgres")]
pub use pg::{PgStore, SCHEMA_DDL};
pub use store::MemoryStore;

//! # stakegate-api
//!
//! The GraphQL surface: queries, mutations, and a subscription, plus anti-
//! corruption DTOs that decouple the wire format from the domain types.

#![forbid(unsafe_code)]

mod context;
mod dto;
mod mutation;
mod query;
mod schema;
mod subscription;

pub use context::ApiContext;
pub use mutation::MutationRoot;
pub use query::QueryRoot;
pub use schema::{build_schema, sdl, StakeGateSchema};
pub use subscription::SubscriptionRoot;

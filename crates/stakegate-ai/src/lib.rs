//! # stakegate-ai
//!
//! A generative-AI yield/SLA advisor for delegators. The default
//! [`HeuristicAdvisor`] is deterministic and always available; the optional
//! [`LlmAdvisor`] (feature `llm`) narrates the recommendation via an LLM and
//! degrades to the heuristic on any error, so the network is never on the
//! critical staking path.

#![forbid(unsafe_code)]

mod advisor;
mod heuristic;
#[cfg(feature = "llm")]
mod llm;

pub use advisor::{StakeAdvice, YieldAdvisor, YieldBand};
pub use heuristic::{net_apr_bps, HeuristicAdvisor};
#[cfg(feature = "llm")]
pub use llm::{LlmAdvisor, LlmConfig};

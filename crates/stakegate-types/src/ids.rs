//! Strongly-typed identifiers, chains, and basis-point newtypes.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::InvalidInput;

const MAX_DELEGATOR_LEN: usize = 64;

/// A supported staking chain. Multi-chain by design.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Chain {
    /// Ethereum (gwei-denominated, 32 ETH validators).
    Ethereum,
    /// Solana (lamport-denominated stake accounts).
    Solana,
}

impl Chain {
    /// Stable wire code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Chain::Ethereum => "ethereum",
            Chain::Solana => "solana",
        }
    }

    /// Base-unit name for the chain (gwei / lamports).
    #[must_use]
    pub const fn base_unit(self) -> &'static str {
        match self {
            Chain::Ethereum => "gwei",
            Chain::Solana => "lamports",
        }
    }
}

/// A unique validator identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ValidatorId(pub Uuid);

impl ValidatorId {
    /// Generate a fresh random validator id.
    #[must_use]
    pub fn new() -> Self {
        ValidatorId(Uuid::new_v4())
    }
}

impl Default for ValidatorId {
    fn default() -> Self {
        ValidatorId::new()
    }
}

impl std::fmt::Display for ValidatorId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A unique delegation identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DelegationId(pub Uuid);

impl DelegationId {
    /// Generate a fresh random delegation id.
    #[must_use]
    pub fn new() -> Self {
        DelegationId(Uuid::new_v4())
    }
}

impl Default for DelegationId {
    fn default() -> Self {
        DelegationId::new()
    }
}

impl std::fmt::Display for DelegationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A validated delegator identifier (wallet handle / account label).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DelegatorId(String);

impl DelegatorId {
    /// Construct, rejecting empty or overlong ids.
    ///
    /// # Errors
    /// [`InvalidInput::InvalidDelegator`] if length is not `1..=64`.
    pub fn new(id: impl Into<String>) -> Result<Self, InvalidInput> {
        let s = id.into();
        if s.is_empty() || s.len() > MAX_DELEGATOR_LEN {
            return Err(InvalidInput::InvalidDelegator {
                max: MAX_DELEGATOR_LEN,
            });
        }
        Ok(DelegatorId(s))
    }

    /// The underlying string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for DelegatorId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A basis-points value in `0..=10000` (100.00%).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Bps(u32);

impl Bps {
    /// One hundred percent.
    pub const FULL: u32 = 10_000;

    /// Construct, clamping to `0..=10000`.
    #[must_use]
    pub const fn new(v: u32) -> Self {
        Bps(if v > Self::FULL { Self::FULL } else { v })
    }

    /// The raw bps.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }

    /// Apply this rate to an amount, truncating.
    #[must_use]
    pub const fn apply(self, amount: u128) -> u128 {
        amount * self.0 as u128 / Self::FULL as u128
    }
}

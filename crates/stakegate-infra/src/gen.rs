//! Deterministic multi-chain fleet generation for demos and tests (no RNG).

use stakegate_types::Chain;

/// A planned validator: label, chain, commission bps, delegator count, stake each.
#[derive(Debug, Clone, Copy)]
pub struct PlannedValidator {
    /// Chain.
    pub chain: Chain,
    /// Commission bps.
    pub commission_bps: u32,
    /// Number of delegators.
    pub delegators: u32,
    /// Stake per delegator (base units).
    pub stake_each: u128,
    /// Uptime bps for the demo epoch.
    pub uptime_bps: u32,
}

/// Produce a deterministic multi-chain fleet of `n` validators alternating
/// ETH/SOL, with parameters derived from the index — reproducible in CI.
#[must_use]
pub fn fleet(n: u32) -> Vec<PlannedValidator> {
    (0..n)
        .map(|i| {
            let chain = if i % 2 == 0 {
                Chain::Ethereum
            } else {
                Chain::Solana
            };
            // Mix bits for spread without RNG.
            let mix = i.wrapping_mul(2_654_435_761);
            let uptime = 9_400 + (mix % 600); // 94.00%..=99.99%
            PlannedValidator {
                chain,
                commission_bps: 300 + (mix % 700), // 3%..=10%
                delegators: 5 + (i % 6),
                stake_each: 365_000 + u128::from(mix % 100_000),
                uptime_bps: uptime,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fleet_is_deterministic_and_mixed() {
        let a = fleet(4);
        let b = fleet(4);
        assert_eq!(a.len(), 4);
        assert_eq!(a[0].chain, Chain::Ethereum);
        assert_eq!(a[1].chain, Chain::Solana);
        assert_eq!(a[0].commission_bps, b[0].commission_bps);
        assert!(a[0].commission_bps <= 1_000);
    }
}

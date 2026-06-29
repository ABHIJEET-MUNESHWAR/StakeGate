//! Reward accounting: the pure, deterministic economic core.
//!
//! Per epoch, a validator earns gross rewards proportional to total stake and a
//! base APR, scaled down by measured SLA uptime. The operator withholds
//! commission; the remainder is distributed pro-rata to delegators. All math is
//! integer (base units) to avoid floating-point drift — trivially testable and
//! benchmarkable, no I/O.

use stakegate_types::{Bps, RewardEpoch};

/// Basis-point denominator (100.00%).
pub const BPS_DENOM: u128 = 10_000;
/// Number of reward epochs per year (used to prorate annual APR to one epoch).
pub const EPOCHS_PER_YEAR: u128 = 365;

/// Compute one epoch's reward split for a validator.
///
/// * `total_stake` — base units staked with the validator.
/// * `apr_bps` — annual percentage rate in basis points.
/// * `commission` — operator commission.
/// * `uptime` — measured SLA uptime; scales gross linearly.
///
/// Time complexity: `O(1)`.
#[must_use]
pub fn epoch_rewards(
    epoch: u64,
    total_stake: u128,
    apr_bps: u32,
    commission: Bps,
    uptime: Bps,
) -> RewardEpoch {
    // annual = stake * apr / 10000; per-epoch = annual / EPOCHS_PER_YEAR.
    let annual = total_stake.saturating_mul(apr_bps as u128) / BPS_DENOM;
    let gross_full = annual / EPOCHS_PER_YEAR;
    // Scale by uptime: low uptime => fewer rewards.
    let gross = uptime.apply(gross_full);
    let commission_cut = commission.apply(gross);
    let net = gross - commission_cut;
    RewardEpoch {
        epoch,
        gross,
        commission: commission_cut,
        net,
        uptime,
    }
}

/// Pro-rata share of `net` for a delegator holding `stake` of `total`.
///
/// Returns 0 when `total` is zero. Time complexity: `O(1)`.
#[must_use]
pub fn delegator_share(net: u128, stake: u128, total: u128) -> u128 {
    if total == 0 {
        return 0;
    }
    net.saturating_mul(stake) / total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_uptime_no_commission() {
        let r = epoch_rewards(1, 365_000, 1_000, Bps::new(0), Bps::new(10_000));
        // annual = 365000 * 0.10 = 36500; per epoch = 100; commission 0.
        assert_eq!(r.gross, 100);
        assert_eq!(r.net, 100);
    }

    #[test]
    fn commission_and_uptime_reduce_net() {
        let r = epoch_rewards(1, 365_000, 1_000, Bps::new(1_000), Bps::new(5_000));
        // gross_full=100, uptime 50% => 50; commission 10% => 5; net=45.
        assert_eq!(r.gross, 50);
        assert_eq!(r.commission, 5);
        assert_eq!(r.net, 45);
    }

    #[test]
    fn shares_sum_within_rounding() {
        let net = 100;
        let a = delegator_share(net, 30, 100);
        let b = delegator_share(net, 70, 100);
        assert_eq!(a + b, 100);
    }

    #[test]
    fn zero_total_is_zero() {
        assert_eq!(delegator_share(100, 10, 0), 0);
    }
}

//! Engine configuration.

/// Tunable engine parameters with safe institutional defaults.
#[derive(Debug, Clone, Copy)]
pub struct StakeConfig {
    /// Token-bucket capacity for inbound staking commands.
    pub rate_capacity: f64,
    /// Refill rate (commands/sec).
    pub rate_refill_per_sec: f64,
    /// Default delegation count cap for read queries.
    pub recent_limit: usize,
    /// SLA uptime floor (bps); below this a validator is jailed at epoch close.
    pub sla_floor_bps: u32,
    /// Base annual reward rate (bps) applied per epoch before commission/SLA.
    pub base_apr_bps: u32,
}

impl Default for StakeConfig {
    fn default() -> Self {
        StakeConfig {
            rate_capacity: 5_000.0,
            rate_refill_per_sec: 5_000.0,
            recent_limit: 50,
            sla_floor_bps: 9_500,
            base_apr_bps: 500,
        }
    }
}

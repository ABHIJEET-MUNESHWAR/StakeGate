//! Advisor trait and value objects.

use async_trait::async_trait;

/// A coarse desirability band for delegating to a validator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YieldBand {
    /// Attractive risk-adjusted yield.
    Strong,
    /// Acceptable but watch SLA/commission.
    Fair,
    /// Avoid: poor SLA or excessive commission.
    Avoid,
}

impl YieldBand {
    /// Stable wire code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            YieldBand::Strong => "strong",
            YieldBand::Fair => "fair",
            YieldBand::Avoid => "avoid",
        }
    }
}

/// Advice for a delegator weighing a validator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StakeAdvice {
    /// Desirability band.
    pub band: YieldBand,
    /// Effective net APR after commission and SLA, in bps.
    pub net_apr_bps: u32,
    /// Human summary.
    pub summary: String,
    /// Recommended action.
    pub action: String,
}

/// Yield/SLA advisor port. Implementations must never panic or block the
/// staking path.
#[async_trait]
pub trait YieldAdvisor: Send + Sync + 'static {
    /// Advise on a validator with `apr_bps` gross APR, `commission_bps`
    /// commission, and `uptime_bps` measured SLA uptime.
    async fn advise(&self, apr_bps: u32, commission_bps: u32, uptime_bps: u32) -> StakeAdvice;
}

//! Deterministic, always-available heuristic advisor.

use async_trait::async_trait;

use crate::advisor::{StakeAdvice, YieldAdvisor, YieldBand};

/// A no-network advisor driven by simple, auditable thresholds.
#[derive(Debug, Clone, Default)]
pub struct HeuristicAdvisor;

/// Net APR = gross * (1 - commission) * uptime, all in bps arithmetic.
#[must_use]
pub fn net_apr_bps(apr_bps: u32, commission_bps: u32, uptime_bps: u32) -> u32 {
    let after_commission =
        u64::from(apr_bps) * u64::from(10_000 - commission_bps.min(10_000)) / 10_000;
    (after_commission * u64::from(uptime_bps.min(10_000)) / 10_000) as u32
}

#[async_trait]
impl YieldAdvisor for HeuristicAdvisor {
    async fn advise(&self, apr_bps: u32, commission_bps: u32, uptime_bps: u32) -> StakeAdvice {
        let net = net_apr_bps(apr_bps, commission_bps, uptime_bps);
        let band = if uptime_bps < 9_500 || commission_bps > 2_000 {
            YieldBand::Avoid
        } else if net >= 400 {
            YieldBand::Strong
        } else {
            YieldBand::Fair
        };
        let summary = format!(
            "gross {apr_bps}bps APR, {commission_bps}bps commission, {uptime_bps}bps uptime => {net}bps net"
        );
        let action = match band {
            YieldBand::Strong => "delegate: strong risk-adjusted yield".to_string(),
            YieldBand::Fair => "delegate cautiously; monitor SLA".to_string(),
            YieldBand::Avoid => "avoid: SLA breach risk or high commission".to_string(),
        };
        StakeAdvice {
            band,
            net_apr_bps: net,
            summary,
            action,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn bands_by_quality() {
        let a = HeuristicAdvisor;
        assert_eq!(a.advise(600, 300, 9_900).await.band, YieldBand::Strong);
        assert_eq!(a.advise(300, 500, 9_800).await.band, YieldBand::Fair);
        assert_eq!(a.advise(600, 300, 9_000).await.band, YieldBand::Avoid);
        assert_eq!(a.advise(600, 3_000, 9_900).await.band, YieldBand::Avoid);
    }

    #[test]
    fn net_apr_math() {
        // 600 * 0.9 * 1.0 = 540
        assert_eq!(net_apr_bps(600, 1_000, 10_000), 540);
    }
}

//! Deterministic staking demo across ETH + SOL.

use std::sync::Arc;

use stakegate_ai::{HeuristicAdvisor, YieldAdvisor};
use stakegate_core::{StakeConfig, StakeEngine};
use stakegate_infra::{fleet, BroadcastBus, MemoryStore};
use stakegate_types::{Bps, DelegatorId, ValidatorStatus};

use crate::config::DemoArgs;

/// Register a multi-chain fleet, delegate, distribute rewards, and print stats.
pub async fn run_demo(args: DemoArgs) -> anyhow::Result<()> {
    let store = Arc::new(MemoryStore::new());
    let bus = Arc::new(BroadcastBus::new(4096));
    let config = StakeConfig::default();
    let engine = StakeEngine::new(store, bus, config);
    let advisor = HeuristicAdvisor;

    let mut jailed = 0u64;
    for (i, p) in fleet(args.validators).into_iter().enumerate() {
        let v = engine
            .register_validator(&format!("val-{i}"), p.chain, p.commission_bps)
            .await?;
        for j in 0..p.delegators {
            engine
                .delegate(v.id, DelegatorId::new(format!("d{i}-{j}"))?, p.stake_each)
                .await?;
        }
        engine
            .distribute_rewards(v.id, args.epoch, Bps::new(p.uptime_bps))
            .await?;
        if engine
            .validator(v.id)
            .await?
            .map(|x| matches!(x.status, ValidatorStatus::Jailed))
            .unwrap_or(false)
        {
            jailed += 1;
        }
    }

    let s = engine.stats().await?;
    let sample = advisor.advise(config.base_apr_bps, 500, 9_900).await;
    println!(
        "validators={} delegations={} total_stake={} rewards={} jailed={}",
        s.validators, s.delegations, s.total_stake, s.rewards, jailed
    );
    println!(
        "advice: band={} net_apr_bps={} :: {}",
        sample.band.code(),
        sample.net_apr_bps,
        sample.action
    );
    Ok(())
}

//! Integration test: drive the engine over the fleet generator end-to-end.

use std::sync::Arc;

use stakegate_core::{StakeConfig, StakeEngine};
use stakegate_infra::{fleet, BroadcastBus, MemoryStore};
use stakegate_types::{Bps, DelegatorId};

#[tokio::test]
async fn fleet_delegates_and_rewards() {
    let store = Arc::new(MemoryStore::new());
    let bus = Arc::new(BroadcastBus::new(256));
    let engine = StakeEngine::new(store.clone(), bus, StakeConfig::default());

    for (i, p) in fleet(6).into_iter().enumerate() {
        let v = engine
            .register_validator(&format!("v{i}"), p.chain, p.commission_bps)
            .await
            .unwrap();
        for j in 0..p.delegators {
            engine
                .delegate(
                    v.id,
                    DelegatorId::new(format!("d{i}-{j}")).unwrap(),
                    p.stake_each,
                )
                .await
                .unwrap();
        }
        engine
            .distribute_rewards(v.id, 1, Bps::new(p.uptime_bps))
            .await
            .unwrap();
    }

    let stats = engine.stats().await.unwrap();
    assert_eq!(stats.validators, 6);
    assert!(stats.total_stake > 0);
    assert!(stats.delegations >= 6);
}

//! Schema assembly.

use async_graphql::{EmptySubscription, Schema};

use crate::context::ApiContext;
use crate::mutation::MutationRoot;
use crate::query::QueryRoot;
use crate::subscription::SubscriptionRoot;

/// The fully-typed StakeGate schema.
pub type StakeGateSchema = Schema<QueryRoot, MutationRoot, SubscriptionRoot>;

const MAX_DEPTH: usize = 12;
const MAX_COMPLEXITY: usize = 512;

/// Build the schema with context and safety limits.
#[must_use]
pub fn build_schema(context: ApiContext) -> StakeGateSchema {
    Schema::build(QueryRoot, MutationRoot, SubscriptionRoot)
        .limit_depth(MAX_DEPTH)
        .limit_complexity(MAX_COMPLEXITY)
        .data(context)
        .finish()
}

/// SDL export for tooling.
#[must_use]
pub fn sdl() -> String {
    Schema::build(QueryRoot, MutationRoot, EmptySubscription)
        .finish()
        .sdl()
}

#[cfg(test)]
mod tests {
    use super::*;
    use stakegate_ai::HeuristicAdvisor;
    use stakegate_core::{StakeConfig, StakeEngine};
    use stakegate_infra::{BroadcastBus, MemoryStore};
    use std::sync::Arc;

    fn ctx() -> ApiContext {
        let store = Arc::new(MemoryStore::new());
        let bus = Arc::new(BroadcastBus::new(16));
        let engine = StakeEngine::new(store, bus.clone(), StakeConfig::default());
        ApiContext::new(engine, Arc::new(HeuristicAdvisor), bus)
    }

    #[tokio::test]
    async fn register_then_query() {
        let schema = build_schema(ctx());
        let r = schema
            .execute(
                "mutation { registerValidator(label: \"eth-1\", chain: \"ethereum\", commissionBps: 500) { chain status } }",
            )
            .await;
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        let s = schema.execute("{ stats { validators } apiVersion }").await;
        assert!(s.errors.is_empty());
    }

    #[tokio::test]
    async fn advise_query() {
        let schema = build_schema(ctx());
        let r = schema
            .execute(
                "{ advise(aprBps: 600, commissionBps: 300, uptimeBps: 9900) { band netAprBps } }",
            )
            .await;
        assert!(r.errors.is_empty(), "{:?}", r.errors);
    }
}

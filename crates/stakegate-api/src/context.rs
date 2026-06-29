//! Shared resolver context.

use std::sync::Arc;

use stakegate_ai::YieldAdvisor;
use stakegate_core::{StakeEngine, StakeEventStream};

/// Dependencies shared by every resolver. Cheap to clone.
#[derive(Clone)]
pub struct ApiContext {
    /// Engine (write + read model).
    pub engine: StakeEngine,
    /// Yield/SLA advisor (heuristic or LLM).
    pub advisor: Arc<dyn YieldAdvisor>,
    /// Live event stream for subscriptions.
    pub events: Arc<dyn StakeEventStream>,
}

impl ApiContext {
    /// Assemble from parts.
    #[must_use]
    pub fn new(
        engine: StakeEngine,
        advisor: Arc<dyn YieldAdvisor>,
        events: Arc<dyn StakeEventStream>,
    ) -> Self {
        ApiContext {
            engine,
            advisor,
            events,
        }
    }
}

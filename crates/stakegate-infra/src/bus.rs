//! Tokio-broadcast event bus implementing both `EventSink` and `StakeEventStream`.

use async_trait::async_trait;
use futures::stream::BoxStream;
use futures::StreamExt;
use stakegate_core::{EventSink, StakeEvent, StakeEventStream};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;

/// A fan-out event bus backed by a Tokio broadcast channel.
pub struct BroadcastBus {
    tx: broadcast::Sender<StakeEvent>,
}

impl BroadcastBus {
    /// Create a bus with the given capacity.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        BroadcastBus { tx }
    }
}

impl Default for BroadcastBus {
    fn default() -> Self {
        BroadcastBus::new(1024)
    }
}

#[async_trait]
impl EventSink for BroadcastBus {
    async fn publish(&self, event: StakeEvent) {
        let _ = self.tx.send(event);
    }
}

impl StakeEventStream for BroadcastBus {
    fn subscribe(&self) -> BoxStream<'static, StakeEvent> {
        BroadcastStream::new(self.tx.subscribe())
            .filter_map(|r| async move { r.ok() })
            .boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stakegate_types::ValidatorId;

    #[tokio::test]
    async fn publishes_and_subscribes() {
        let bus = BroadcastBus::new(8);
        let mut s = bus.subscribe();
        bus.publish(StakeEvent::ValidatorRegistered {
            validator: ValidatorId::new(),
            chain: "ethereum",
            commission: 500,
        })
        .await;
        let ev = s.next().await.unwrap();
        assert_eq!(ev.kind(), "validator_registered");
    }
}

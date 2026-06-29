//! Subscription root: live audit event stream.

use async_graphql::{Context, Result, Subscription};
use futures::{Stream, StreamExt};

use crate::context::ApiContext;

/// Subscription resolvers.
pub struct SubscriptionRoot;

#[Subscription]
impl SubscriptionRoot {
    /// Stream every audit event as a wire code string.
    async fn events(&self, ctx: &Context<'_>) -> Result<impl Stream<Item = String>> {
        let api = ctx.data::<ApiContext>()?;
        Ok(api.events.subscribe().map(|e| e.kind().to_string()))
    }
}

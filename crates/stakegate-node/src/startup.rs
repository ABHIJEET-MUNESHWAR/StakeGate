//! Server wiring and graceful shutdown.

use std::sync::Arc;

use anyhow::Result;
use async_graphql::http::GraphiQLSource;
use async_graphql_axum::{GraphQL, GraphQLSubscription};
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use axum::{Extension, Router};
use metrics_exporter_prometheus::PrometheusHandle;
use stakegate_ai::{HeuristicAdvisor, YieldAdvisor};
use stakegate_api::{build_schema, ApiContext};
use stakegate_core::{StakeConfig, StakeEngine};
use stakegate_infra::{BroadcastBus, MemoryStore};

use crate::config::{Advisor, ServeArgs};

/// Build the shared API context with in-memory adapters.
#[must_use]
pub fn build_context(args: &ServeArgs) -> ApiContext {
    let store = Arc::new(MemoryStore::new());
    let bus = Arc::new(BroadcastBus::new(args.event_capacity));
    let engine = StakeEngine::new(store, bus.clone(), StakeConfig::default());
    let advisor: Arc<dyn YieldAdvisor> = match args.advisor {
        Advisor::Heuristic | Advisor::Llm => Arc::new(HeuristicAdvisor),
    };
    ApiContext::new(engine, advisor, bus)
}

/// Assemble the axum router.
pub fn build_app(ctx: ApiContext, metrics: PrometheusHandle) -> Router {
    let schema = build_schema(ctx);
    Router::new()
        .route(
            "/graphql",
            get(graphiql).post_service(GraphQL::new(schema.clone())),
        )
        .route_service("/graphql/ws", GraphQLSubscription::new(schema))
        .route("/health/live", get(|| async { "ok" }))
        .route("/health/ready", get(|| async { "ready" }))
        .route("/metrics", get(move || async move { metrics.render() }))
        .layer(Extension(()))
}

async fn graphiql() -> impl IntoResponse {
    Html(
        GraphiQLSource::build()
            .endpoint("/graphql")
            .subscription_endpoint("/graphql/ws")
            .finish(),
    )
}

/// Run the server until SIGINT/SIGTERM.
///
/// # Errors
/// Binding or serving failures.
pub async fn run_server(args: ServeArgs, metrics: PrometheusHandle) -> Result<()> {
    let ctx = build_context(&args);
    let app = build_app(ctx, metrics);
    let addr = format!("{}:{}", args.host, args.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "stakegate listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use metrics_exporter_prometheus::PrometheusBuilder;

    #[test]
    fn builds_app() {
        let h = PrometheusBuilder::new().build_recorder().handle();
        let _ = build_app(build_context(&ServeArgs::default()), h);
    }
}

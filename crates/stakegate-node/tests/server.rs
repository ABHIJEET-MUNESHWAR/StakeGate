//! Server smoke test.

use metrics_exporter_prometheus::PrometheusBuilder;
use stakegate_node::config::ServeArgs;
use stakegate_node::startup::{build_app, build_context};

#[tokio::test]
async fn app_builds_with_defaults() {
    let h = PrometheusBuilder::new().build_recorder().handle();
    let _app = build_app(build_context(&ServeArgs::default()), h);
}

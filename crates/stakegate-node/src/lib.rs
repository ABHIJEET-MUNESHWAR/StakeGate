//! Library surface for the node (testable run dispatch).

pub mod config;
pub mod demo;
pub mod startup;
pub mod telemetry;

use anyhow::Result;
use config::{Cli, Command};

/// Run the CLI.
///
/// # Errors
/// Propagates serve/demo failures.
pub async fn run(cli: Cli) -> Result<()> {
    telemetry::init_tracing(cli.log_json);
    match cli.command {
        Command::Serve(args) => {
            let metrics = telemetry::install_recorder()?;
            startup::run_server(args, metrics).await
        }
        Command::Demo(args) => demo::run_demo(args).await,
    }
}

//! Binary entry point.

use clap::Parser;
use stakegate_node::config::Cli;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    stakegate_node::run(Cli::parse()).await
}

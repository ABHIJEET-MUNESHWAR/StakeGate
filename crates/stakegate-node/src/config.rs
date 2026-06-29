//! CLI configuration.

use clap::{Args, Parser, Subcommand, ValueEnum};

/// StakeGate — a multi-chain staking gateway with reward accounting and SLA.
#[derive(Debug, Parser)]
#[command(name = "stakegate", version, about)]
pub struct Cli {
    /// Emit logs as JSON.
    #[arg(long, global = true, env = "STAKEGATE_LOG_JSON")]
    pub log_json: bool,
    /// Subcommand.
    #[command(subcommand)]
    pub command: Command,
}

/// Top-level subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Run the GraphQL server.
    Serve(ServeArgs),
    /// Run a deterministic staking demo and print a report.
    Demo(DemoArgs),
}

/// Advisor backend.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Advisor {
    /// Deterministic heuristic.
    #[default]
    Heuristic,
    /// LLM-backed (feature `llm`).
    Llm,
}

/// `serve` arguments.
#[derive(Debug, Args, Clone)]
pub struct ServeArgs {
    /// Bind host.
    #[arg(long, env = "STAKEGATE_HOST", default_value = "127.0.0.1")]
    pub host: String,
    /// Bind port.
    #[arg(long, env = "STAKEGATE_PORT", default_value_t = 8080)]
    pub port: u16,
    /// Event capacity.
    #[arg(long, default_value_t = 4096)]
    pub event_capacity: usize,
    /// Advisor backend.
    #[arg(long, value_enum, default_value_t = Advisor::default())]
    pub advisor: Advisor,
}

impl Default for ServeArgs {
    fn default() -> Self {
        ServeArgs {
            host: "127.0.0.1".into(),
            port: 8080,
            event_capacity: 4096,
            advisor: Advisor::Heuristic,
        }
    }
}

/// `demo` arguments.
#[derive(Debug, Args, Clone)]
pub struct DemoArgs {
    /// Number of validators to register (alternating ETH/SOL).
    #[arg(long, default_value_t = 50)]
    pub validators: u32,
    /// Reward epoch number to close.
    #[arg(long, default_value_t = 1)]
    pub epoch: u64,
    /// Advisor backend.
    #[arg(long, value_enum, default_value_t = Advisor::default())]
    pub advisor: Advisor,
}

impl Default for DemoArgs {
    fn default() -> Self {
        DemoArgs {
            validators: 50,
            epoch: 1,
            advisor: Advisor::Heuristic,
        }
    }
}

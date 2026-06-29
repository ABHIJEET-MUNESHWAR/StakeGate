# StakeGate

[![CI](https://github.com/ABHIJEET-MUNESHWAR/StakeGate/actions/workflows/ci.yml/badge.svg)](https://github.com/ABHIJEET-MUNESHWAR/StakeGate/actions)
![Stars](https://img.shields.io/github/stars/ABHIJEET-MUNESHWAR/StakeGate?style=social)
![Issues](https://img.shields.io/github/issues/ABHIJEET-MUNESHWAR/StakeGate)
![Last commit](https://img.shields.io/github/last-commit/ABHIJEET-MUNESHWAR/StakeGate)
![Rust](https://img.shields.io/badge/rust-1.89-orange)
![License](https://img.shields.io/badge/license-Apache--2.0-blue)

A **multi-chain (Ethereum + Solana) staking gateway** in Rust: validator
registration, stake delegation, deterministic per-epoch **reward accounting**,
**SLA-based jailing**, an event-sourced audit trail (CQRS), and a generative-AI
**yield advisor** with graceful fallback. Built for the node-operations and
staking-API concerns of institutional staking providers.

## Table of Contents
1. [Architecture](#architecture)
2. [Components](#components)
3. [Flows](#flows)
4. [Reward model](#reward-model)
5. [API](#api)
6. [Setup](#setup)
7. [Tests](#tests)
8. [Performance](#performance)
9. [Guidelines mapping](#guidelines-mapping)

## Architecture

```mermaid
flowchart LR
    Client -->|GraphQL| API
    API --> Core[StakeEngine]
    Core --> Store[(Chain-partitioned Postgres)]
    Core --> Bus[Broadcast Bus]
    Core --> Reward[Reward Accounting]
    Core --> AI[Yield Advisor]
    Bus -->|subscriptions| Client
    Core --> Metrics[Prometheus]
```

Hexagonal Cargo workspace; dependencies point inward. Adapters live in `infra`;
the domain core has no web/db deps. Validators are partitioned by chain.

## Components

| Crate | Responsibility |
|---|---|
| `stakegate-types` | Validated newtypes: `ValidatorId`, `Chain`, `Bps`, `Delegation` |
| `stakegate-resilience` | Clock, timeout, retry, rate limiter, circuit breaker |
| `stakegate-core` | `StakeEngine` write model, reward accounting, ports, events |
| `stakegate-ai` | Heuristic + optional LLM yield advisor (graceful fallback) |
| `stakegate-infra` | Memory store, broadcast bus, chain-partitioned Postgres, fleet gen |
| `stakegate-api` | async-graphql queries/mutations/subscription + DTOs |
| `stakegate-node` | CLI, axum server, telemetry, deterministic ETH+SOL demo |

## Flows

```mermaid
sequenceDiagram
    Client->>API: registerValidator(chain, commission)
    Client->>API: delegate(validator, amount)
    API->>Core: rate limit + validate
    Core->>Store: persist + bump total_stake
    Core->>Bus: Delegated
    Client->>API: distributeRewards(epoch, uptime)
    Core->>Reward: epoch_rewards(stake, apr, commission, uptime)
    Reward-->>Core: gross/commission/net split
    Core->>Store: accrue pro-rata to delegators
    Note over Core: uptime below SLA floor -> Jailed
    Core->>Bus: RewardsDistributed
```

## Reward model

Per epoch a validator earns, in integer base units:

$$\text{gross} = \left\lfloor \frac{\text{stake} \cdot \text{apr}_{bps}}{10^4 \cdot 365} \right\rfloor \cdot \frac{\text{uptime}_{bps}}{10^4}$$

The operator withholds commission; the remainder is split pro-rata by stake.
Uptime below the SLA floor (default 9500 bps) jails the validator.

## API
GraphQL at `/graphql`, subscriptions at `/graphql/ws`, health at `/health/*`, metrics at `/metrics`.
Queries: `validators`, `validator`, `delegation`, `recentDelegations`, `stats`, `advise`.
Mutations: `registerValidator`, `delegate`, `undelegate`, `distributeRewards`.

## Setup
```bash
cargo run -- demo --validators 50
cargo run -- serve --port 8080
```

## Tests
18 test suites across all crates, all passing (`cargo test --workspace --all-features`).
Demo output: `validators=50 delegations=371 total_stake=153048742 rewards=18985 jailed=9`.

## Performance
`epoch_rewards` and `delegator_share` are `O(1)` integer math; benchmarked via
`cargo bench` (`reward_bench`).

| Operation | Complexity |
|---|---|
| `epoch_rewards` | O(1) |
| `delegator_share` | O(1) |
| `distribute_rewards` | O(d) over a validator's delegations |

## Guidelines mapping
See [EVALUATION.md](EVALUATION.md).

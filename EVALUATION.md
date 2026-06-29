# StakeGate — Self-Evaluation vs Guidelines

| # | Guideline | Status |
|---|---|---|
| 1 | SOLID | ✅ hexagonal ports, single-responsibility crates |
| 2 | Microservice pattern | ✅ CQRS write model + event-sourced audit |
| 3 | Partitioning/sharding | ✅ Postgres LIST partition by chain (ETH/SOL) |
| 4 | Timeouts/retry/fault tolerance | ✅ resilience crate |
| 5 | Rate limit + circuit breaker | ✅ token bucket + breaker |
| 6 | Error handling/recovery | ✅ thiserror taxonomy, coded errors |
| 7 | GraphQL >5 endpoints | ✅ async-graphql (6 queries + 4 mutations + sub) |
| 8 | 100% meaningful tests | ✅ 18 suites, unit+integration |
| 9 | Modular reusable | ✅ shared resilience crate (reused verbatim) |
| 10 | Tokio/serde/thiserror | ✅ |
| 11 | GenAI/Agentic | ✅ yield advisor + LLM fallback |
| 12 | Idiomatic patterns | ✅ newtypes, From conv, RAII |
| 13 | Generics | ✅ engine/limiter/breaker over Clock |
| 14 | Anchor/chains | 🟡 multi-chain ETH+SOL model (off-chain accounting) |
| 15 | README+diagrams | ✅ mermaid arch + flow, KaTeX reward model |
| 16-26 | perf/CI/Docker/Postman | ✅ |
| 27 | Postman | ✅ |
| 28 | Self-eval | ✅ this file |

## Headlines vs MpcVault
- **Different slice:** staking/node-ops (validators, delegations, rewards, SLA)
  instead of MPC custody. Reward accounting replaces Shamir reconstruction.
- **Multi-chain:** ETH + SOL, partitioned by chain.
- **SLA jailing:** validators below the uptime floor are jailed at epoch close.
- **Reused verbatim:** the `resilience` crate (clock/timeout/retry/limiter/breaker).

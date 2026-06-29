-- StakeGate initial schema: chain-partitioned validators + delegations.
-- Validators are LIST-partitioned by chain so ETH and SOL stake live in
-- separate physical tables, enabling per-chain maintenance and scaling.

CREATE TABLE IF NOT EXISTS validators (
    id               UUID        NOT NULL,
    label            TEXT        NOT NULL,
    chain            TEXT        NOT NULL,
    commission       INT         NOT NULL,
    uptime           INT         NOT NULL,
    total_stake      TEXT        NOT NULL,
    lifetime_rewards TEXT        NOT NULL,
    status           TEXT        NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (id, chain)
) PARTITION BY LIST (chain);

CREATE TABLE IF NOT EXISTS validators_eth
    PARTITION OF validators FOR VALUES IN ('ethereum');
CREATE TABLE IF NOT EXISTS validators_sol
    PARTITION OF validators FOR VALUES IN ('solana');

CREATE TABLE IF NOT EXISTS delegations (
    id               UUID        PRIMARY KEY,
    validator        UUID        NOT NULL,
    delegator        TEXT        NOT NULL,
    amount           TEXT        NOT NULL,
    accrued_rewards  TEXT        NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_delegations_validator ON delegations (validator);
CREATE INDEX IF NOT EXISTS idx_delegations_delegator ON delegations (delegator);

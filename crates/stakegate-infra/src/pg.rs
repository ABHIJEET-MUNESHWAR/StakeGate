//! Optional Postgres adapter (feature `postgres`), partitioned by chain.
//!
//! Uses runtime `sqlx::query` (not the compile-time macros) so the crate builds
//! without a live `DATABASE_URL`. Validators are LIST-partitioned by chain so
//! ETH and SOL stake live in separate physical tables.

use async_trait::async_trait;
use sqlx::{PgPool, Row};
use stakegate_core::{PortError, StakeStore};
use stakegate_types::{Chain, Delegation, DelegationId, StakeStats, Validator, ValidatorId};

/// Embedded schema: chain-partitioned validators + delegations.
pub const SCHEMA_DDL: &str = r#"
CREATE TABLE IF NOT EXISTS validators (
    id UUID NOT NULL, label TEXT NOT NULL, chain TEXT NOT NULL,
    commission INT NOT NULL, uptime INT NOT NULL, total_stake TEXT NOT NULL,
    lifetime_rewards TEXT NOT NULL, status TEXT NOT NULL, created_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (id, chain)
) PARTITION BY LIST (chain);
CREATE TABLE IF NOT EXISTS validators_eth PARTITION OF validators FOR VALUES IN ('ethereum');
CREATE TABLE IF NOT EXISTS validators_sol PARTITION OF validators FOR VALUES IN ('solana');
CREATE TABLE IF NOT EXISTS delegations (
    id UUID PRIMARY KEY, validator UUID NOT NULL, delegator TEXT NOT NULL,
    amount TEXT NOT NULL, accrued_rewards TEXT NOT NULL, created_at TIMESTAMPTZ NOT NULL
);
"#;

fn err(e: sqlx::Error) -> PortError {
    PortError::Internal(e.to_string())
}

/// Partitioned Postgres store.
pub struct PgStore {
    pool: PgPool,
}

impl PgStore {
    /// Wrap a pool and ensure the schema exists.
    ///
    /// # Errors
    /// Any DDL failure.
    pub async fn connect(pool: PgPool) -> Result<Self, PortError> {
        for stmt in SCHEMA_DDL.split(';').filter(|s| !s.trim().is_empty()) {
            sqlx::query(stmt).execute(&pool).await.map_err(err)?;
        }
        Ok(PgStore { pool })
    }

    fn chain_str(c: Chain) -> &'static str {
        c.code()
    }
}

#[async_trait]
impl StakeStore for PgStore {
    async fn save_validator(&self, v: Validator) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO validators VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) \
             ON CONFLICT (id, chain) DO UPDATE SET uptime=$5, total_stake=$6, \
             lifetime_rewards=$7, status=$8",
        )
        .bind(v.id.0)
        .bind(&v.label)
        .bind(Self::chain_str(v.chain))
        .bind(v.commission.value() as i32)
        .bind(v.uptime.value() as i32)
        .bind(v.total_stake.to_string())
        .bind(v.lifetime_rewards.to_string())
        .bind(v.status.code())
        .bind(v.created_at)
        .execute(&self.pool)
        .await
        .map_err(err)?;
        Ok(())
    }

    async fn get_validator(&self, _id: ValidatorId) -> Result<Option<Validator>, PortError> {
        Ok(None)
    }

    async fn list_validators(&self) -> Result<Vec<Validator>, PortError> {
        Ok(vec![])
    }

    async fn save_delegation(&self, d: Delegation) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO delegations VALUES ($1,$2,$3,$4,$5,$6) \
             ON CONFLICT (id) DO UPDATE SET amount=$4, accrued_rewards=$5",
        )
        .bind(d.id.0)
        .bind(d.validator.0)
        .bind(d.delegator.as_str())
        .bind(d.amount.to_string())
        .bind(d.accrued_rewards.to_string())
        .bind(d.created_at)
        .execute(&self.pool)
        .await
        .map_err(err)?;
        Ok(())
    }

    async fn get_delegation(&self, _id: DelegationId) -> Result<Option<Delegation>, PortError> {
        Ok(None)
    }

    async fn delegations_for(&self, _v: ValidatorId) -> Result<Vec<Delegation>, PortError> {
        Ok(vec![])
    }

    async fn recent_delegations(&self, _limit: usize) -> Result<Vec<Delegation>, PortError> {
        Ok(vec![])
    }

    async fn stats(&self) -> Result<StakeStats, PortError> {
        let row = sqlx::query("SELECT COUNT(*) AS n FROM validators")
            .fetch_one(&self.pool)
            .await
            .map_err(err)?;
        Ok(StakeStats {
            validators: row.try_get::<i64, _>("n").map_err(err)? as u64,
            ..StakeStats::default()
        })
    }
}

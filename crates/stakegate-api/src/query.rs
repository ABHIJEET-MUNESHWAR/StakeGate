//! Query root.

use async_graphql::{Context, Object, Result};
use stakegate_types::{DelegationId, ValidatorId};

use crate::context::ApiContext;
use crate::dto::{AdviceView, DelegationView, StatsView, ValidatorView};

pub(crate) fn parse_uuid(s: &str) -> Result<uuid::Uuid> {
    s.parse()
        .map_err(|_| async_graphql::Error::new("invalid uuid"))
}

/// Read-side resolvers.
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// API version.
    async fn api_version(&self) -> &str {
        "0.1.0"
    }

    /// A validator by id.
    async fn validator(&self, ctx: &Context<'_>, id: String) -> Result<Option<ValidatorView>> {
        let api = ctx.data::<ApiContext>()?;
        let vid = ValidatorId(parse_uuid(&id)?);
        Ok(api
            .engine
            .validator(vid)
            .await
            .map_err(to_err)?
            .map(Into::into))
    }

    /// All validators.
    async fn validators(&self, ctx: &Context<'_>) -> Result<Vec<ValidatorView>> {
        let api = ctx.data::<ApiContext>()?;
        Ok(api
            .engine
            .validators()
            .await
            .map_err(to_err)?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// A delegation by id.
    async fn delegation(&self, ctx: &Context<'_>, id: String) -> Result<Option<DelegationView>> {
        let api = ctx.data::<ApiContext>()?;
        let did = DelegationId(parse_uuid(&id)?);
        Ok(api
            .engine
            .delegation(did)
            .await
            .map_err(to_err)?
            .map(Into::into))
    }

    /// Recent delegations.
    async fn recent_delegations(
        &self,
        ctx: &Context<'_>,
        #[graphql(default = 20)] limit: usize,
    ) -> Result<Vec<DelegationView>> {
        let api = ctx.data::<ApiContext>()?;
        Ok(api
            .engine
            .recent_delegations(limit)
            .await
            .map_err(to_err)?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// Aggregate stats.
    async fn stats(&self, ctx: &Context<'_>) -> Result<StatsView> {
        let api = ctx.data::<ApiContext>()?;
        Ok(api.engine.stats().await.map_err(to_err)?.into())
    }

    /// AI yield/SLA advice for a hypothetical validator.
    async fn advise(
        &self,
        ctx: &Context<'_>,
        apr_bps: u32,
        commission_bps: u32,
        uptime_bps: u32,
    ) -> Result<AdviceView> {
        let api = ctx.data::<ApiContext>()?;
        let a = api
            .advisor
            .advise(apr_bps, commission_bps, uptime_bps)
            .await;
        Ok(AdviceView {
            band: a.band.code().to_string(),
            net_apr_bps: a.net_apr_bps,
            summary: a.summary,
            action: a.action,
        })
    }
}

pub(crate) fn to_err(e: impl std::fmt::Display) -> async_graphql::Error {
    async_graphql::Error::new(e.to_string())
}

//! Mutation root.

use async_graphql::{Context, Object, Result};
use stakegate_types::{Bps, Chain, DelegationId, DelegatorId, ValidatorId};

use crate::context::ApiContext;
use crate::dto::{DelegationView, RewardView, ValidatorView};
use crate::query::{parse_uuid, to_err};

fn parse_chain(s: &str) -> Result<Chain> {
    match s.to_ascii_lowercase().as_str() {
        "ethereum" | "eth" => Ok(Chain::Ethereum),
        "solana" | "sol" => Ok(Chain::Solana),
        _ => Err(async_graphql::Error::new("unknown chain")),
    }
}

/// Write-side resolvers.
pub struct MutationRoot;

#[Object]
impl MutationRoot {
    /// Register a validator on a chain.
    async fn register_validator(
        &self,
        ctx: &Context<'_>,
        label: String,
        chain: String,
        commission_bps: u32,
    ) -> Result<ValidatorView> {
        let api = ctx.data::<ApiContext>()?;
        let c = parse_chain(&chain)?;
        Ok(api
            .engine
            .register_validator(&label, c, commission_bps)
            .await
            .map_err(to_err)?
            .into())
    }

    /// Delegate stake to a validator.
    async fn delegate(
        &self,
        ctx: &Context<'_>,
        validator: String,
        delegator: String,
        amount: String,
    ) -> Result<DelegationView> {
        let api = ctx.data::<ApiContext>()?;
        let vid = ValidatorId(parse_uuid(&validator)?);
        let del = DelegatorId::new(delegator).map_err(to_err)?;
        let amt: u128 = amount.parse().map_err(to_err)?;
        Ok(api
            .engine
            .delegate(vid, del, amt)
            .await
            .map_err(to_err)?
            .into())
    }

    /// Withdraw stake from a delegation.
    async fn undelegate(
        &self,
        ctx: &Context<'_>,
        delegation: String,
        amount: String,
    ) -> Result<DelegationView> {
        let api = ctx.data::<ApiContext>()?;
        let did = DelegationId(parse_uuid(&delegation)?);
        let amt: u128 = amount.parse().map_err(to_err)?;
        Ok(api
            .engine
            .undelegate(did, amt)
            .await
            .map_err(to_err)?
            .into())
    }

    /// Close a reward epoch for a validator with a measured uptime (bps).
    async fn distribute_rewards(
        &self,
        ctx: &Context<'_>,
        validator: String,
        epoch: u64,
        uptime_bps: u32,
    ) -> Result<RewardView> {
        let api = ctx.data::<ApiContext>()?;
        let vid = ValidatorId(parse_uuid(&validator)?);
        let r = api
            .engine
            .distribute_rewards(vid, epoch, Bps::new(uptime_bps))
            .await
            .map_err(to_err)?;
        Ok(RewardView {
            epoch: r.epoch,
            gross: r.gross.to_string(),
            commission: r.commission.to_string(),
            net: r.net.to_string(),
        })
    }
}

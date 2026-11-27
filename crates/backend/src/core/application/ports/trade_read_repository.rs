use crate::core::domain::aggregates::trade::Trade;
use anyhow::Result;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait TradeReadRepository: Send + Sync {
    async fn get_trades(
        &self,
        cycle_id: Uuid,
        synthetic_order_id: Option<Uuid>,
    ) -> Result<Vec<Trade>>;
}

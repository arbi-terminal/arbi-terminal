use crate::core::domain::aggregates::trade::Trade;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait TradeWriteRepository: Send + Sync {
    async fn add(&self, t: &Trade) -> Result<()>;
}

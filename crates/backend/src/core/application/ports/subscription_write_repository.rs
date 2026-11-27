use crate::core::domain::aggregates::subscription::Subscription;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait SubscriptionWriteRepository: Send + Sync {
    async fn add_or_update(&self, s: &Subscription) -> Result<()>;
    async fn delete(&self, trade_ticker: &str) -> Result<()>;
}

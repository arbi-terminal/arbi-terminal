use crate::core::domain::aggregates::subscription::Subscription;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait SubscriptionReadRepository: Send + Sync {
    async fn get_all(&self) -> Result<Vec<Subscription>>;
}

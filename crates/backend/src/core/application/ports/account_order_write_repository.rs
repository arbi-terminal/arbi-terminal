use anyhow::Result;
use async_trait::async_trait;

use crate::core::domain::aggregates::account_order::AccountOrder;

#[async_trait]
pub trait AccountOrderWriteRepository: Send + Sync {
    async fn add(&self, order: &AccountOrder) -> Result<()>;
    async fn delete(&self, account_id: &str, order_id: &str) -> Result<()>;
}

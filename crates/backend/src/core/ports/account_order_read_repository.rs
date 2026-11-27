use anyhow::Result;
use async_trait::async_trait;

use crate::core::domain::aggregates::account_order::AccountOrder;

#[async_trait]
pub trait AccountOrderReadRepository: Send + Sync {
    async fn get_orders(&self, account_id: &str) -> Result<Vec<AccountOrder>>;
}

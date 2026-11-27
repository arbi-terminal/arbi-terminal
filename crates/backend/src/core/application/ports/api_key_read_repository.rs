use anyhow::Result;
use async_trait::async_trait;

use crate::shared::common::APIKeyType;

#[async_trait]
pub trait APIKeyReadRepository: Send + Sync {
    async fn api_key_exists(&self, key_type: APIKeyType) -> Result<bool>;
}

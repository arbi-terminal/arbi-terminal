use crate::shared::common::APIKeyType;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait APIKeyInnerReadRepository: Send + Sync {
    async fn get_api_key(&self, key_type: APIKeyType) -> Result<Option<String>>;
}

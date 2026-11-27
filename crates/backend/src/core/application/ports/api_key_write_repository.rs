use crate::{core::domain::aggregates::api_key::APIKey, shared::common::APIKeyType};
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait APIKeyWriteRepository: Send + Sync {
    async fn save_api_key(&self, api_key: &APIKey) -> Result<()>;
    async fn delete_api_key(&self, key_type: APIKeyType) -> Result<()>;
}

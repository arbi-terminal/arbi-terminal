use crate::shared::common::APIKeyType;
use anyhow::{Context, Result};
use async_trait::async_trait;

use super::key_store_impl::entry;
use crate::core::ports::api_key_inner_read_repository::APIKeyInnerReadRepository;

pub struct APIKeyInnerReadRepositoryImpl;

#[async_trait]
impl APIKeyInnerReadRepository for APIKeyInnerReadRepositoryImpl {
    async fn get_api_key(&self, key_type: APIKeyType) -> Result<Option<String>> {
        tokio::task::spawn_blocking(move || -> Result<Option<String>> {
            match entry(key_type)?.get_password() {
                Ok(api_key) => Ok(Some(api_key)),
                Err(keyring::Error::NoEntry) => Ok(None),
                Err(error) => {
                    Err(anyhow::Error::new(error)).context("failed to read API key from keyring")
                }
            }
        })
        .await
        .context("API key read query failed")?
    }
}

impl APIKeyInnerReadRepositoryImpl {
    pub fn new() -> Self {
        Self
    }
}

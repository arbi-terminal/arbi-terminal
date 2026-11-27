use anyhow::{Context, Result};
use async_trait::async_trait;

use crate::{
    core::application::ports::api_key_read_repository::APIKeyReadRepository,
    shared::common::APIKeyType,
};

use super::key_store_impl::entry;

pub struct APIKeyReadRepositoryImpl;

#[async_trait]
impl APIKeyReadRepository for APIKeyReadRepositoryImpl {
    async fn api_key_exists(&self, key_type: APIKeyType) -> Result<bool> {
        tokio::task::spawn_blocking(move || -> Result<bool> {
            match entry(key_type)?.inner.get_credential() {
                Ok(_) => Ok(true),
                Err(keyring::Error::NoEntry) => Ok(false),
                Err(error) => {
                    Err(anyhow::Error::new(error)).context("failed to check API key existence")
                }
            }
        })
        .await
        .context("API key existence query failed")?
    }
}

impl APIKeyReadRepositoryImpl {
    pub fn new() -> Self {
        Self
    }
}

use crate::{core::domain::aggregates::api_key::APIKey, shared::common::APIKeyType};
use anyhow::{Context, Result};
use async_trait::async_trait;

use super::key_store_impl::entry;
use crate::core::application::ports::api_key_write_repository::APIKeyWriteRepository;

pub struct APIKeyWriteRepositoryImpl;

#[async_trait]
impl APIKeyWriteRepository for APIKeyWriteRepositoryImpl {
    async fn save_api_key(&self, api_key: &APIKey) -> Result<()> {
        let api_key = api_key.clone();
        tokio::task::spawn_blocking(move || -> Result<()> {
            entry(api_key.key_type)?
                .set_password(&api_key.api_key)
                .context("failed to save API key to keyring")
        })
        .await
        .context("API key save command failed")?
    }

    async fn delete_api_key(&self, key_type: APIKeyType) -> Result<()> {
        tokio::task::spawn_blocking(move || -> Result<()> {
            let entry = entry(key_type)?;
            match entry.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(error) => {
                    Err(anyhow::Error::new(error)).context("failed to delete API key from keyring")
                }
            }
        })
        .await
        .context("API key delete command failed")?
    }
}

impl APIKeyWriteRepositoryImpl {
    pub fn new() -> Self {
        Self
    }
}

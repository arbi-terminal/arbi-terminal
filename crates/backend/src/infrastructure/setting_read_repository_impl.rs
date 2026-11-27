use std::sync::Arc;

use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::query_scalar;

use crate::core::{
    application::ports::setting_read_repository::SettingReadRepository,
    domain::aggregates::setting::Setting,
};

use super::db_impl::DB;

pub struct SettingReadRepositoryImpl {
    db: Arc<DB>,
}

#[async_trait]
impl SettingReadRepository for SettingReadRepositoryImpl {
    async fn get_setting(&self, key: &str) -> Result<Option<Setting>> {
        let s_s = query_scalar::<_, String>("SELECT description FROM setting WHERE key = ?")
            .bind(key)
            .fetch_optional(&self.db.pool)
            .await
            .context("failed to read setting from database")?;

        s_s.map(|s| {
            serde_json::from_str::<Setting>(&s).context("failed to deserialize stored setting")
        })
        .transpose()
    }
}

impl SettingReadRepositoryImpl {
    pub fn new(db: Arc<DB>) -> Self {
        Self { db }
    }
}

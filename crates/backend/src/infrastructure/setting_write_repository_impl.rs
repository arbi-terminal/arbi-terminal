use std::sync::Arc;

use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::query;

use crate::core::{
    application::ports::setting_write_repository::SettingWriteRepository,
    domain::aggregates::setting::Setting,
};

use super::db_impl::DB;

pub struct SettingWriteRepositoryImpl {
    db: Arc<DB>,
}

#[async_trait]
impl SettingWriteRepository for SettingWriteRepositoryImpl {
    async fn save(&self, setting: &Setting) -> Result<()> {
        let json = serde_json::to_string_pretty(setting).context("failed to serialize setting")?;

        query(
            "INSERT INTO setting (key, description) VALUES (?, ?) \
             ON CONFLICT(key) DO UPDATE SET description = excluded.description",
        )
        .bind(&setting.key)
        .bind(&json)
        .execute(&self.db.pool)
        .await
        .map(|_| ())
        .context("failed to save setting to database")
    }
}

impl SettingWriteRepositoryImpl {
    pub fn new(db: Arc<DB>) -> Self {
        Self { db }
    }
}

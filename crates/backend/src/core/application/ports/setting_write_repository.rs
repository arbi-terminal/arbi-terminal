use anyhow::Result;
use async_trait::async_trait;

use crate::core::domain::aggregates::setting::Setting;

#[async_trait]
pub trait SettingWriteRepository: Send + Sync {
    async fn save(&self, setting: &Setting) -> Result<()>;
}

use anyhow::Result;
use async_trait::async_trait;

use crate::core::domain::aggregates::setting::Setting;

#[async_trait]
pub trait SettingReadRepository: Send + Sync {
    /// Returns `None` for an absent key; storage and decoding failures retain their causes.
    async fn get_setting(&self, key: &str) -> Result<Option<Setting>>;
}

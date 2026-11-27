//! What the interface keeps between runs: JSON under string keys, stored by
//! `API::save_setting` / `API::get_setting`. Each key is declared once, next to
//! its data. Values are never logged, only keys. `serde_json` errors quote the
//! value, so only their category and position are logged.

use backend::api::service::{commands::SaveSetting, queries::GetSetting};
use serde::{Serialize, de::DeserializeOwned};
use tracing::warn;

use crate::BackendAPI;

/// `None` for a missing key, a failed read or an outdated value: callers fall back to defaults.
pub(crate) async fn load<T: DeserializeOwned>(backend_api: &BackendAPI, key: &str) -> Option<T> {
    let query = GetSetting {
        key: key.to_owned(),
    };
    let setting = backend_api
        .get_setting(&query)
        .await
        .inspect_err(|error| warn!(key, %error, "setting not loaded, default used"))
        .ok()
        .flatten()?;
    serde_json::from_str(&setting.description)
        .inspect_err(|error| {
            warn!(
                key,
                category = ?error.classify(),
                line = error.line(),
                column = error.column(),
                "saved setting not readable, default used"
            )
        })
        .ok()
}

/// A failure is only logged: nothing on screen depends on the save.
pub(crate) async fn save<T: Serialize>(backend_api: &BackendAPI, key: &str, value: &T) {
    let description = match serde_json::to_string(value) {
        Ok(description) => description,
        Err(error) => {
            warn!(key, category = ?error.classify(), "setting not serialized, not saved");
            return;
        }
    };
    let command = SaveSetting {
        key: key.to_owned(),
        description,
    };
    if let Err(error) = backend_api.save_setting(&command).await {
        warn!(key, %error, "setting not saved");
    }
}

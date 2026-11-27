//! Which commands ask the user before they are sent, kept in the settings.

use serde::{Deserialize, Serialize};

use crate::{BackendAPI, persistence};

const CONFIRMATIONS_KEY: &str = "confirmations";

/// One field per confirmation. A field the saved value lacks is on, so a new
/// confirmation starts on for everyone.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Confirmations {
    pub(crate) opening_order: bool,
}

impl Default for Confirmations {
    fn default() -> Self {
        Self {
            opening_order: true,
        }
    }
}

/// All on when nothing is saved or the saved value is unreadable.
pub(crate) async fn load(backend_api: &BackendAPI) -> Confirmations {
    persistence::load(backend_api, CONFIRMATIONS_KEY)
        .await
        .unwrap_or_default()
}

pub(crate) async fn save(backend_api: &BackendAPI, confirmations: &Confirmations) {
    persistence::save(backend_api, CONFIRMATIONS_KEY, confirmations).await;
}

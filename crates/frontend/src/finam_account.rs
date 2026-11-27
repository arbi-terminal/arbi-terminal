//! The trading account new cycles are created on, kept in the settings.

use gpui_kit::App;

use crate::{BackendAPI, persistence};

/// The chosen account's id; `null` when none is chosen.
const FINAM_ACCOUNT_KEY: &str = "finam_account";

/// `None` when no account is chosen.
pub(crate) async fn load_saved(backend_api: &BackendAPI) -> Option<String> {
    persistence::load::<Option<String>>(backend_api, FINAM_ACCOUNT_KEY)
        .await
        .flatten()
}

/// A failed save is only logged.
pub(crate) fn save(backend_api: &BackendAPI, account_id: &str, cx: &App) {
    store(backend_api, Some(account_id.to_owned()), cx);
}

/// No account is chosen any more; a failed save is only logged.
pub(crate) fn clear(backend_api: &BackendAPI, cx: &App) {
    store(backend_api, None, cx);
}

fn store(backend_api: &BackendAPI, account_id: Option<String>, cx: &App) {
    let backend_api = backend_api.clone();
    cx.spawn(async move |_| persistence::save(&backend_api, FINAM_ACCOUNT_KEY, &account_id).await)
        .detach();
}

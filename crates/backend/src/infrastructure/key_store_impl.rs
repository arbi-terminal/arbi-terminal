use anyhow::{Context, Result};
use keyring::Entry;

use crate::shared::common::APIKeyType;

const KEYRING_SERVICE: &str = "trading-terminal";

pub(super) fn entry(key_type: APIKeyType) -> Result<Entry> {
    let user = match key_type {
        APIKeyType::FinamTradeAPI => "finam-api-key",
        APIKeyType::SIAPI => "si-api-key",
    };
    Entry::new(KEYRING_SERVICE, user).context("failed to create keyring entry")
}

use crate::shared::common::APIKeyType;

#[derive(Clone)]
pub struct APIKey {
    pub key_type: APIKeyType,
    pub api_key: String,
}

impl APIKey {
    pub fn new(key_type: APIKeyType, api_key: String) -> Self {
        Self { key_type, api_key }
    }
}

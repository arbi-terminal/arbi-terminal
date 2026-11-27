use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Setting {
    pub key: String,
    pub description: String,
}

impl Setting {
    pub fn new(key: String, description: String) -> Self {
        Self { key, description }
    }
}

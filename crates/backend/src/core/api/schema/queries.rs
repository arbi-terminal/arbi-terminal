use crate::shared::common::APIKeyType;
use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
pub struct APIKeyExists {
    pub key_type: APIKeyType,
}

#[derive(Debug)]
pub struct GetSubscription {
    pub trade_ticker: String,
}

#[derive(Debug, Clone, Copy)]
pub struct GetCycle {
    pub id: Uuid,
}

#[derive(Debug, Clone, Copy)]
pub struct GetTrades {
    pub cycle_id: Uuid,
    pub synthetic_order_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct GetSetting {
    pub key: String,
}

use crate::shared::common::OrderStatus;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub struct AssetParams {
    pub is_tradable: Option<bool>,
}

#[derive(Debug)]
pub struct ScheduleInterval {
    pub r#type: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

#[derive(Debug)]
pub struct Account {
    pub account_id: String,
    pub r#type: String,
    pub equity: Option<Decimal>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderState {
    pub order_id: String,
    pub exec_id: String,
    pub status: OrderStatus,
    pub transact_at: Option<DateTime<Utc>>,
    pub accept_at: Option<DateTime<Utc>>,
    pub withdraw_at: Option<DateTime<Utc>>,
    pub initial_quantity: Option<Decimal>,
    pub executed_quantity: Option<Decimal>,
    pub remaining_quantity: Option<Decimal>,
    pub triggered_order_id: String,
    pub status_description: Option<String>,
}

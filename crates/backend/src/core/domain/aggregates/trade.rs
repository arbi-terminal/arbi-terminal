use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::common::Side;

#[derive(Debug, Deserialize, Serialize)]
pub struct Trade {
    pub id: Uuid,
    pub cycle_id: Uuid,
    pub group_id: Uuid,
    pub synthetic_order_id: Uuid,
    pub trade_id: String,
    pub trade_ticker: String,
    pub price: Decimal,
    pub size: Decimal,
    pub side: Side,
    pub timestamp: DateTime<Utc>,
    pub order_id: String,
    pub account_id: String,
    pub comment: String,
    pub accrued_interest: Option<Decimal>,
    pub currency: String,
    pub commission: Option<Commission>,
}

impl Trade {
    pub fn new(
        cycle_id: Uuid,
        group_id: Uuid,
        synthetic_order_id: Uuid,
        trade_id: &str,
        trade_ticker: &str,
        price: Decimal,
        size: Decimal,
        side: Side,
        timestamp: DateTime<Utc>,
        order_id: &str,
        account_id: &str,
        comment: &str,
        accrued_interest: Option<Decimal>,
        currency: &str,
        commission: Option<Commission>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            cycle_id,
            group_id,
            synthetic_order_id,
            trade_id: trade_id.into(),
            trade_ticker: trade_ticker.into(),
            price,
            size,
            side,
            timestamp,
            order_id: order_id.into(),
            account_id: account_id.into(),
            comment: comment.into(),
            accrued_interest,
            currency: currency.into(),
            commission,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Commission {
    pub value: Option<Decimal>,
    pub currency: String,
}

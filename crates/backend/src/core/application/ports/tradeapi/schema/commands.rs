use crate::shared::common::{OrderType, Side, StopCondition, TimeInForce, ValidBefore};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Clone)]
pub struct SubscribeOrderBook {
    pub trade_ticker: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct UnsubscribeOrderBook {
    pub trade_ticker: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlaceOrder {
    pub account_id: String,
    pub trade_ticker: String,
    pub quantity: Decimal,
    pub side: Side,
    pub order_type: OrderType,
    pub time_in_force: TimeInForce,
    pub limit_price: Option<Decimal>,
    pub stop_price: Option<Decimal>,
    pub stop_condition: StopCondition,
    pub legs: Vec<OrderLeg>,
    pub client_order_id: String,
    pub valid_before: ValidBefore,
    pub comment: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderLeg {
    pub trade_ticker: String,
    pub quantity: Decimal,
    pub side: Side,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelOrder {
    pub account_id: String,
    pub order_id: String,
}

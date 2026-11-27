use crate::shared::common::{
    OrderStatus, OrderType, Portfolio, Side, StopCondition, TimeInForce, ValidBefore,
};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

// --- Market data ---

#[derive(Debug, Clone)]
pub enum MarketDataEvent {
    OrderBookUpdated(OrderBookUpdated),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderBookUpdated {
    pub trade_ticker: String,
    pub asks: Vec<OrderBookLevel>,
    pub bids: Vec<OrderBookLevel>,
    pub is_snapshot: bool,
    pub timestamp: DateTime<Utc>,
    pub sent_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderBookLevel {
    pub price: Decimal,
    pub quantity: Decimal,
}

// --- Trading ---

#[derive(Debug, Clone)]
pub enum TradingEvent {
    OrdersUpdated(OrdersUpdated),
    TradesUpdated(TradesUpdated),
    AccountUpdated(AccountUpdated),
}

// Orders

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrdersUpdated {
    pub account_id: String,
    pub orders: Vec<OrderState>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderState {
    pub order_id: String,
    pub exec_id: String,
    pub status: OrderStatus,
    pub order: Option<Order>,
    pub transact_at: Option<DateTime<Utc>>,
    pub accept_at: Option<DateTime<Utc>>,
    pub withdraw_at: Option<DateTime<Utc>>,
    pub initial_quantity: Option<Decimal>,
    pub executed_quantity: Option<Decimal>,
    pub remaining_quantity: Option<Decimal>,
    pub sltp_order: Option<SLTPOrder>,
    pub triggered_order_id: String,
    pub status_description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Order {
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SLTPOrder {
    pub account_id: String,
    pub trade_ticker: String,
    pub side: Side,
    pub quantity_sl: Option<Decimal>,
    pub sl_price: Option<Decimal>,
    pub limit_price: Option<Decimal>,
    pub quantity_tp: Option<Decimal>,
    pub tp_price: Option<Decimal>,
    pub tp_guard_spread: Option<Decimal>,
    pub tp_spread_measure: i32,
    pub client_order_id: String,
    pub valid_before: ValidBefore,
    pub valid_expiry_time: Option<DateTime<Utc>>,
    pub comment: String,
    pub sl_qty_measure: i32,
    pub tp_qty_measure: i32,
    pub sl_guard_time: Option<i32>,
    pub tp_guard_time: Option<i32>,
}

// Trades

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradesUpdated {
    pub account_id: String,
    pub trades: Vec<AccountTrade>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountTrade {
    pub trade_id: String,
    pub trade_ticker: String,
    pub price: Option<Decimal>,
    pub size: Option<Decimal>,
    pub side: Side,
    pub timestamp: Option<DateTime<Utc>>,
    pub order_id: String,
    pub account_id: String,
    pub comment: String,
    pub accrued_interest: Option<Decimal>,
    pub currency: String,
    pub commission: Option<Commission>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Commission {
    pub value: Option<Decimal>,
    pub currency: String,
}

// Account

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountUpdated {
    pub account_id: String,
    pub account_type: String,
    pub status: String,
    pub equity: Option<Decimal>,
    pub unrealized_profit: Option<Decimal>,
    pub positions: Vec<Position>,
    pub cash: Vec<Cash>,
    pub portfolio: Option<Portfolio>,
    pub open_account_date: Option<DateTime<Utc>>,
    pub first_trade_date: Option<DateTime<Utc>>,
    pub first_non_trade_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub trade_ticker: String,
    pub quantity: Option<Decimal>,
    pub average_price: Option<Decimal>,
    pub current_price: Option<Decimal>,
    pub maintenance_margin: Option<Decimal>,
    pub daily_pnl: Option<Decimal>,
    pub unrealized_pnl: Option<Decimal>,
    pub current_price_currency: String,
    pub average_price_currency: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cash {
    pub currency: String,
    pub amount: Decimal,
}

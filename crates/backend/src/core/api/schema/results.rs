use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use std::collections::{BTreeMap, HashMap};
use uuid::Uuid;

use crate::shared::ast::AST;
use crate::shared::common::{CycleStatus, OrderKind, Side, SyntheticOrderStatus, TradeDirection};

#[derive(Debug)]
pub struct Account {
    pub account_id: String,
    pub r#type: String,
    pub equity: Option<Decimal>,
}

#[derive(Debug)]
pub struct Cycle {
    pub id: Uuid,
    pub spread_id: Uuid,
    pub name: String,
    pub direction: TradeDirection,
    pub trading_signal_formula: String,
    pub opening_qty_limit: Decimal,
    pub assets: Vec<Asset>,
    pub ast: AST,
    pub is_ready: bool,
    pub status: CycleStatus,
    pub groups: HashMap<Uuid, Group>,
    pub open_pnl: Option<Decimal>,
    pub closed_pnl: Option<Decimal>,
    pub created: DateTime<Utc>,
}

#[derive(Debug)]
pub struct Group {
    pub id: Uuid,
    pub number: Option<u64>,
    pub orders: HashMap<Uuid, Order>,
    pub opening_qty: Decimal,
    pub opening_filled_qty: Decimal,
    pub take_profit_qty: Decimal,
    pub take_profit_filled_qty: Decimal,
    pub stop_loss_qty: Decimal,
    pub stop_loss_filled_qty: Decimal,
    pub open_pnl: Option<Decimal>,
    pub closed_pnl: Option<Decimal>,
}

#[derive(Debug)]
pub struct Order {
    pub id: Uuid,
    pub number: Option<u64>,
    pub opder_kind: OrderKind,
    pub qty: Decimal,
    pub price: Decimal,
    pub status: SyntheticOrderStatus,
    pub filled_qty: Decimal,
    pub avg_fill_spread: Option<Decimal>,
    pub filled_amount: Option<Decimal>,
    pub fill_fees: Option<Decimal>,
}

#[derive(Debug, Clone)]
pub struct Fee {
    pub fix_per_unit: Decimal,
    pub rate_per_unit: Decimal,
}

#[derive(Debug)]
pub struct SyntheticLot {
    pub size: Decimal,
    pub is_direct: bool,
    pub maker_fee: Fee,
    pub taker_fee: Fee,
}

#[derive(Debug)]
pub struct ScheduleInterval {
    pub r#type: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

#[derive(Debug)]
pub struct OrderBook {
    pub asks: BTreeMap<Decimal, Decimal>,
    pub bids: BTreeMap<Decimal, Decimal>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug)]
pub struct Asset {
    pub account_id: String,
    pub ticker: String,
    pub trade_ticker: String,
    pub step_size: Decimal,
    pub tick_size: Decimal,
    pub tick_step_price_in_variation_margin_currency: Option<Decimal>,
    pub synthetic_lot: Option<SyntheticLot>,
    pub is_active: bool,
    pub schedule_intervals: Vec<ScheduleInterval>,
    pub order_book: Option<OrderBook>,
}

#[derive(Debug)]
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

#[derive(Debug)]
pub struct Commission {
    pub value: Option<Decimal>,
    pub currency: String,
}

#[derive(Debug)]
pub struct Setting {
    pub key: String,
    pub description: String,
}

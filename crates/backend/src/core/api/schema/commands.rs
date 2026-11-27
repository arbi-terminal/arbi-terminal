use crate::shared::common::{APIKeyType, OrderKind, OrderStatus, Side, TradeDirection};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use url::Url;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct SaveAPIKey {
    pub key_type: APIKeyType,
    pub api_key: String,
}

#[derive(Debug, Clone, Copy)]
pub struct DeleteAPIKey {
    pub key_type: APIKeyType,
}

#[derive(Debug, Clone)]
pub struct Create {
    pub id: Uuid,
    pub name: String,
    pub spread_id: Uuid,
    pub direction: TradeDirection,
    pub trading_signal_formula: String,
    pub opening_qty_limit: Decimal,
    pub asset_descriptions: Vec<AssetDescription>,
    pub order_descriptions: Vec<OrderDescription>,
}

#[derive(Debug, Clone, Copy)]
pub struct Delete {
    pub id: Uuid,
}

#[derive(Debug, Clone)]
pub struct AddOrders {
    pub id: Uuid,
    pub group_id: Uuid,
    pub order_descriptions: Vec<OrderDescription>,
}

#[derive(Debug, Clone, Copy)]
pub struct DeleteOrder {
    pub id: Uuid,
    pub group_id: Uuid,
    pub order_id: Uuid,
}

#[derive(Debug, Clone, Copy)]
pub struct UpdateOrder {
    pub id: Uuid,
    pub group_id: Uuid,
    pub order_id: Uuid,
    pub order_description: OrderDescription,
}

#[derive(Debug)]
pub struct UpdateOnOrderBook {
    pub id: Uuid,
    pub trade_ticker: String,
    pub asks: Vec<OrderBookLevel>,
    pub bids: Vec<OrderBookLevel>,
    pub is_snapshot: bool,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct UpdateOnTrade {
    pub id: Uuid,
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

#[derive(Debug, Clone)]
pub struct UpdateOnOrderState {
    pub id: Uuid,
    pub order_id: String,
    pub status: OrderStatus,
    pub order: AccountOrderDescription,
    pub transact_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct SaveSetting {
    pub key: String,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct SaveDiagnosticData {
    pub url: Url,
}

#[derive(Debug, Clone)]
pub struct AccountOrderDescription {
    pub account_id: String,
    pub trade_ticker: String,
}

#[derive(Debug, Clone)]
pub struct Commission {
    pub value: Option<Decimal>,
    pub currency: String,
}

#[derive(Debug, Clone)]
pub struct Fee {
    pub fix_per_unit: Decimal,
    pub rate_per_unit: Decimal,
}

#[derive(Debug, Clone)]
pub struct SyntheticLot {
    pub size: Decimal,
    pub is_direct: bool,
    pub maker_fee: Fee,
    pub taker_fee: Fee,
}

#[derive(Debug, Clone)]
pub struct AssetDescription {
    pub account_id: String,
    pub ticker: String,
    pub trade_ticker: String,
    pub step_size: Decimal,
    pub tick_size: Decimal,
    pub tick_step_price_in_variation_margin_currency: Option<Decimal>,
    pub synthetic_lot: Option<SyntheticLot>,
}

#[derive(Debug)]
pub struct OrderBookLevel {
    pub price: Decimal,
    pub quantity: Decimal,
}

#[derive(Debug, Clone, Copy)]
pub struct OrderDescription {
    pub opder_kind: OrderKind,
    pub price: Decimal,
    pub qty: Decimal,
}

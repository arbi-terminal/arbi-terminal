use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::shared::common::FeeType;

#[derive(Debug, Deserialize)]
pub struct Spread {
    pub id: Uuid,
    pub name: String,
    pub is_owned: bool,
    pub assets: Vec<Asset>,
    pub formula: String,
    pub trading_signal_formula: Option<String>,
    pub display_settings: String,
    pub is_ready: bool,
    pub status: String,
    pub variable_names: HashSet<String>,
    pub variables: HashMap<String, Decimal>,
    pub eval_error: Option<String>,
    pub created: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SyntheticLot {
    pub size: Decimal,
    pub is_direct: bool,
}

#[derive(Debug, Deserialize)]
pub struct Quote {
    pub value: Decimal,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct Asset {
    pub id: Uuid,
    pub ticker: String,
    pub trade_ticker: String,
    pub variant_specific: VariantSpecific,
    pub ask: Option<Quote>,
    pub bid: Option<Quote>,
    pub last: Option<Quote>,
    pub funding_rate: Option<Quote>,
    pub quote: Option<Quote>,
    pub implied_dividend: Option<Quote>,
    pub initial_margin: Option<Quote>,
    pub is_in_trading_signal_formula: bool,
    pub synthetic_lot: Option<SyntheticLot>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "variant")]
pub enum VariantSpecific {
    #[serde(rename = "futures")]
    Futures {
        step_size: Decimal,
        tick_size: Decimal,
        scale: i32,
        quote_currency: String,
        contract_size: Decimal,
        expired: DateTime<Utc>,
    },
    #[serde(rename = "moex_futures")]
    MoexFutures {
        step_size: Decimal,
        tick_size: Decimal,
        tick_step_price_in_quote_currency: Decimal,
        variation_margin_currency: String,
        tick_step_price_in_variation_margin_currency: Decimal,
        fee_type: FeeType,
        scale: i32,
        quote_currency: String,
        contract_size: Decimal,
        initial_margin: Decimal,
        expired: DateTime<Utc>,
    },
    #[serde(rename = "moex_futures_stock")]
    MoexFuturesStock {
        step_size: Decimal,
        tick_size: Decimal,
        tick_step_price_in_quote_currency: Decimal,
        variation_margin_currency: String,
        tick_step_price_in_variation_margin_currency: Decimal,
        fee_type: FeeType,
        scale: i32,
        quote_currency: String,
        contract_size: Decimal,
        initial_margin: Decimal,
        implied_dividend: Decimal,
        expired: DateTime<Utc>,
    },
    #[serde(rename = "perpetual")]
    Perpetual {
        step_size: Decimal,
        tick_size: Decimal,
        scale: i32,
        quote_currency: String,
        contract_size: Decimal,
    },
    #[serde(rename = "moex_perpetual")]
    MoexPerpetual {
        step_size: Decimal,
        tick_size: Decimal,
        tick_step_price_in_quote_currency: Decimal,
        variation_margin_currency: String,
        tick_step_price_in_variation_margin_currency: Decimal,
        fee_type: FeeType,
        scale: i32,
        quote_currency: String,
        contract_size: Decimal,
        initial_margin: Decimal,
    },
    #[serde(rename = "instrument")]
    Instrument {
        step_size: Decimal,
        tick_size: Decimal,
        scale: i32,
        quote_currency: String,
        lot_size: Decimal,
    },
    #[serde(rename = "moex_bond")]
    MoexBond {
        step_size: Decimal,
        tick_size: Decimal,
        scale: i32,
        quote_currency: String,
        lot_size: Decimal,
        face_value: Decimal,
        expired: DateTime<Utc>,
    },
    #[serde(rename = "currency")]
    Currency {
        tick_size: Decimal,
        scale: i32,
        quote_currency: String,
        base_currency: String,
        lot_size: Decimal,
    },
    #[serde(rename = "rate")]
    Rate { scale: i32 },
    #[serde(rename = "crypto_perpetual")]
    CryptoPerpetual {
        step_size: Decimal,
        tick_size: Decimal,
        lifecycle_status: String,
        exchange_link: String,
        base_asset: String,
        quote_currency: String,
        contract_size: Decimal,
        min_notional: Decimal,
        root: String,
    },
    #[serde(rename = "crypto_perpetual_hyperliquid")]
    CryptoPerpetualHyperliquid {
        step_size: Decimal,
        lifecycle_status: String,
        exchange_link: String,
        base_asset: String,
        quote_currency: String,
        root: String,
    },
    #[serde(rename = "crypto_spot")]
    CryptoSpot {
        step_size: Decimal,
        tick_size: Decimal,
        is_margin_trading_allowed: bool,
        exchange_link: String,
        base_asset: String,
        quote_currency: String,
        min_notional: Decimal,
        root: String,
    },
    #[serde(rename = "crypto_otc")]
    CryptoOtc {
        step_size: Decimal,
        tick_size: Decimal,
        lifecycle_status: String,
        exchange_link: String,
        base_asset: String,
        quote_currency: String,
        root: String,
    },
    #[serde(rename = "inactive")]
    Inactive {
        #[serde(flatten)]
        payload: Value,
    },
}

#[derive(Debug, Deserialize)]
pub struct Collection {
    pub id: Uuid,
    pub name: String,
    pub is_public: bool,
    pub index: i32,
    pub display_settings: String,
}

#[derive(Debug, Deserialize)]
pub struct FormulaHistory {
    pub variables: HashMap<String, Vec<VariableHistory>>,
}

#[derive(Debug, Deserialize)]
pub struct VariableHistory {
    pub value: Decimal,
    pub timestamp: DateTime<Utc>,
}

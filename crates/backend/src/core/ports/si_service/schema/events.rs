use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct SpreadUpdated {
    pub id: Uuid,
    pub assets: Vec<Asset>,
    pub is_ready: bool,
    pub status: String,
    pub variable_names: HashSet<String>,
    pub variables: HashMap<String, Decimal>,
    pub eval_error: Option<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct Quote {
    pub value: Decimal,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct Asset {
    pub id: Uuid,
    pub ask: Option<Quote>,
    pub bid: Option<Quote>,
    pub last: Option<Quote>,
    pub funding_rate: Option<Quote>,
    pub quote: Option<Quote>,
    pub implied_dividend: Option<Quote>,
    pub initial_margin: Option<Quote>,
}

#[derive(Debug, Deserialize)]
pub struct SpreadDeleted {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", content = "event")]
pub enum Event {
    #[serde(rename = "spread_updated")]
    SpreadUpdated(SpreadUpdated),
    #[serde(rename = "spread_deleted")]
    SpreadDeleted(SpreadDeleted),
}

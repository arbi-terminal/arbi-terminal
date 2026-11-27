use std::collections::HashSet;

use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct GetSpreads {
    pub collection_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct GetPublicSpreads {
    pub collection_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct GetSpread {
    pub id: Uuid,
}

#[derive(Debug, Clone)]
pub struct GetSpreadCollections {
    pub id: Uuid,
}

#[derive(Debug, Clone, Serialize)]
pub struct GetFormulaHistory {
    pub asset_ids: HashSet<Uuid>,
    pub timeframe: Timeframe,
    pub start: DateTime<Utc>,
    pub count: u32,
    pub formula: String,
}

#[derive(Debug, Clone, Serialize)]
pub enum Timeframe {
    #[serde(rename = "minute")]
    Minute,
    #[serde(rename = "minute_5")]
    Minute5,
    #[serde(rename = "minute_15")]
    Minute15,
    #[serde(rename = "minute_30")]
    Minute30,
    #[serde(rename = "hour")]
    Hour,
    #[serde(rename = "day")]
    Day,
}

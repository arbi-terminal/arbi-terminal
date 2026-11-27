use std::collections::HashMap;

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::{
    core::api::schema::results::{Asset, Group},
    shared::common::CycleStatus,
};

#[derive(Debug)]
pub struct CycleUpdated {
    pub id: Uuid,
    pub assets: Vec<Asset>,
    pub is_ready: bool,
    pub status: CycleStatus,
    pub groups: HashMap<Uuid, Group>,
    pub open_pnl: Option<Decimal>,
    pub closed_pnl: Option<Decimal>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug)]
pub struct CycleDeleted {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug)]
pub enum Event {
    CycleUpdated(CycleUpdated),
    CycleDeleted(CycleDeleted),
}

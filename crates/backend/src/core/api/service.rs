use std::collections::HashSet;

use crate::core::api::schema::{
    commands::{
        AddOrders, Create, Delete, DeleteAPIKey, DeleteOrder, SaveAPIKey, SaveDiagnosticData, SaveSetting,
        UpdateOnOrderBook, UpdateOnOrderState, UpdateOnTrade, UpdateOrder,
    },
    errors::Error,
    queries::{APIKeyExists, GetCycle, GetSetting, GetSubscription, GetTrades},
    results::{Account, Cycle, Setting, Trade},
};
use async_trait::async_trait;
use uuid::Uuid;

/// Business-rule failures use concrete `Error` variants; technical failures use `Error::Internal`.
#[async_trait]
pub trait Service: Send + Sync {
    async fn save_api_key(&self, c: &SaveAPIKey) -> Result<(), Error>;
    async fn delete_api_key(&self, c: &DeleteAPIKey) -> Result<(), Error>;

    async fn create(&self, c: &Create) -> Result<(), Error>;
    async fn delete(&self, c: &Delete) -> Result<(), Error>;
    async fn add_orders(&self, c: &AddOrders) -> Result<(), Error>;
    async fn delete_order(&self, c: &DeleteOrder) -> Result<(), Error>;
    async fn update_order(&self, c: &UpdateOrder) -> Result<(), Error>;
    async fn update_on_order_book(&self, c: &UpdateOnOrderBook) -> Result<(), Error>;
    async fn update_on_trade(&self, c: &UpdateOnTrade) -> Result<(), Error>;
    async fn update_on_order_state(&self, c: &UpdateOnOrderState) -> Result<(), Error>;
    async fn update_assets(&self) -> Result<(), Error>;

    async fn save_setting(&self, c: &SaveSetting) -> Result<(), Error>;

    async fn save_diagnostic_data(&self, c: &SaveDiagnosticData) -> Result<(), Error>;

    async fn api_key_exists(&self, q: &APIKeyExists) -> Result<bool, Error>;

    async fn get_accounts(&self) -> Result<Vec<Account>, Error>;

    async fn get_subscription(&self, q: &GetSubscription) -> HashSet<Uuid>;

    async fn get_cycles(&self) -> Result<Vec<Cycle>, Error>;
    async fn get_cycle(&self, q: &GetCycle) -> Result<Option<Cycle>, Error>;

    async fn get_trades(&self, q: &GetTrades) -> Result<Vec<Trade>, Error>;

    async fn get_setting(&self, q: &GetSetting) -> Result<Option<Setting>, Error>;
}

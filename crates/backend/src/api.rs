//! Public contract shared by the UI and backend adapters.

use async_trait::async_trait;

// Keep the existing DTOs as the source of truth and expose them through the
// application contract, so the UI does not import backend ports directly.
pub use crate::core::api::schema as service;
pub use crate::core::ports::si_service::schema as si;
pub use crate::shared::common::{
    APIKeyType, CycleStatus, FeeType, OrderKind, Side, SyntheticOrderStatus, TradeDirection,
};

use service::{
    commands::{
        AddOrders, Create, Delete, DeleteAPIKey, DeleteOrder, SaveAPIKey, SaveDiagnosticData,
        SaveSetting, UpdateOrder,
    },
    errors::Error as ServiceError,
    events::Event as ServiceEvent,
    queries::{APIKeyExists, GetCycle, GetSetting, GetTrades},
    results::{Account, Cycle, Setting, Trade},
};
use si::{
    commands::SubscribeSpreads,
    errors::Error as SIError,
    events::Event as SIEvent,
    queries::{GetFormulaHistory, GetPublicSpreads, GetSpread, GetSpreadCollections, GetSpreads},
    results::{Collection, FormulaHistory, Spread},
};

/// Operations and events available to the UI.
#[async_trait]
pub trait API {
    async fn save_api_key(&self, c: &SaveAPIKey) -> Result<(), ServiceError>;
    async fn delete_api_key(&self, c: &DeleteAPIKey) -> Result<(), ServiceError>;

    async fn create_cycle(&self, c: &Create) -> Result<(), ServiceError>;
    async fn delete_cycle(&self, c: &Delete) -> Result<(), ServiceError>;

    async fn add_orders(&self, c: &AddOrders) -> Result<(), ServiceError>;
    async fn delete_order(&self, c: &DeleteOrder) -> Result<(), ServiceError>;
    async fn update_order(&self, c: &UpdateOrder) -> Result<(), ServiceError>;

    async fn save_setting(&self, c: &SaveSetting) -> Result<(), ServiceError>;
    async fn save_diagnostic_data(&self, c: &SaveDiagnosticData) -> Result<(), ServiceError>;

    async fn api_key_exists(&self, q: &APIKeyExists) -> Result<bool, ServiceError>;
    async fn get_accounts(&self) -> Result<Vec<Account>, ServiceError>;
    async fn get_cycles(&self) -> Result<Vec<Cycle>, ServiceError>;
    async fn get_cycle(&self, q: &GetCycle) -> Result<Option<Cycle>, ServiceError>;
    async fn get_trades(&self, q: &GetTrades) -> Result<Vec<Trade>, ServiceError>;
    async fn get_setting(&self, q: &GetSetting) -> Result<Option<Setting>, ServiceError>;

    async fn next_service_event(&self) -> Option<ServiceEvent>;

    async fn get_si_public_collections(&self) -> Result<Vec<Collection>, SIError>;
    async fn get_si_collections(&self) -> Result<Vec<Collection>, SIError>;
    async fn get_si_spread_collections(
        &self,
        q: &GetSpreadCollections,
    ) -> Result<Vec<Collection>, SIError>;
    async fn get_si_public_spreads(&self, q: &GetPublicSpreads) -> Result<Vec<Spread>, SIError>;
    async fn get_si_spreads(&self, q: &GetSpreads) -> Result<Vec<Spread>, SIError>;
    async fn get_si_spread(&self, q: &GetSpread) -> Result<Option<Spread>, SIError>;
    async fn get_si_formula_history(
        &self,
        q: &GetFormulaHistory,
    ) -> Result<FormulaHistory, SIError>;

    async fn subscribe_si_spreads(&self, c: &SubscribeSpreads) -> Result<(), SIError>;

    async fn next_si_event(&self) -> Option<SIEvent>;
}

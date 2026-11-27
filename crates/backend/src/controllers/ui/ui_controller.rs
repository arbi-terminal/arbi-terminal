use std::sync::Arc;

use anyhow::Context;
use async_trait::async_trait;
use tokio::runtime::Handle;
use tokio::task::JoinSet;

use tracing::error;

use crate::api::{
    API,
    service::{
        commands::{
            AddOrders, Create, Delete, DeleteAPIKey, DeleteOrder, SaveAPIKey, SaveDiagnosticData,
            SaveSetting, UpdateOrder,
        },
        errors::Error as ServiceError,
        events::Event as ServiceEvent,
        queries::{APIKeyExists, GetCycle, GetSetting, GetTrades},
        results::{Account, Cycle, Setting, Trade},
    },
    si::{
        commands::SubscribeSpreads,
        errors::Error as SIError,
        events::Event as SIEvent,
        queries::{
            GetFormulaHistory, GetPublicSpreads, GetSpread, GetSpreadCollections, GetSpreads,
        },
        results::{Collection, FormulaHistory, Spread},
    },
};
use crate::core::{
    api::service::Service,
    ports::{
        events_handler::EventsHandler,
        si_service::{
            si_service_client::SIServiceClient, si_service_events_handler::SIServiceEventsHandler,
        },
    },
};

pub struct UIController {
    runtime: Handle,
    service: Arc<dyn Service>,
    events_handler: Arc<dyn EventsHandler>,
    si_service_client: Arc<dyn SIServiceClient>,
    si_events_handler: Arc<dyn SIServiceEventsHandler>,
}

#[async_trait]
impl API for UIController {
    async fn save_api_key(&self, c: &SaveAPIKey) -> Result<(), ServiceError> {
        let service = self.service.clone();
        let command = c.clone();
        self.runtime
            .spawn(async move { service.save_api_key(&command).await })
            .await
            .context("save_api_key task failed")?
    }

    async fn delete_api_key(&self, c: &DeleteAPIKey) -> Result<(), ServiceError> {
        let service = self.service.clone();
        let command = *c;
        self.runtime
            .spawn(async move { service.delete_api_key(&command).await })
            .await
            .context("delete_api_key task failed")?
    }

    async fn create_cycle(&self, c: &Create) -> Result<(), ServiceError> {
        let service = self.service.clone();
        let command = c.clone();
        self.runtime
            .spawn(async move { service.create(&command).await })
            .await
            .context("create_cycle task failed")?
    }

    async fn delete_cycle(&self, c: &Delete) -> Result<(), ServiceError> {
        let service = self.service.clone();
        let command = *c;
        self.runtime
            .spawn(async move { service.delete(&command).await })
            .await
            .context("delete_cycle task failed")?
    }

    async fn add_orders(&self, c: &AddOrders) -> Result<(), ServiceError> {
        let service = self.service.clone();
        let command = c.clone();
        self.runtime
            .spawn(async move { service.add_orders(&command).await })
            .await
            .context("add_orders task failed")?
    }

    async fn delete_order(&self, c: &DeleteOrder) -> Result<(), ServiceError> {
        let service = self.service.clone();
        let command = *c;
        self.runtime
            .spawn(async move { service.delete_order(&command).await })
            .await
            .context("delete_order task failed")?
    }

    async fn update_order(&self, c: &UpdateOrder) -> Result<(), ServiceError> {
        let service = self.service.clone();
        let command = *c;
        self.runtime
            .spawn(async move { service.update_order(&command).await })
            .await
            .context("update_order task failed")?
    }

    async fn save_setting(&self, c: &SaveSetting) -> Result<(), ServiceError> {
        let service = self.service.clone();
        let command = c.clone();
        self.runtime
            .spawn(async move { service.save_setting(&command).await })
            .await
            .context("save_setting task failed")?
    }

    async fn save_diagnostic_data(&self, c: &SaveDiagnosticData) -> Result<(), ServiceError> {
        let service = self.service.clone();
        let command = c.clone();
        self.runtime
            .spawn(async move { service.save_diagnostic_data(&command).await })
            .await
            .context("save_diagnostic_data task failed")?
    }

    async fn api_key_exists(&self, q: &APIKeyExists) -> Result<bool, ServiceError> {
        let service = self.service.clone();
        let query = *q;
        self.runtime
            .spawn(async move { service.api_key_exists(&query).await })
            .await
            .context("API key existence query task failed")?
    }

    async fn get_accounts(&self) -> Result<Vec<Account>, ServiceError> {
        let service = self.service.clone();
        self.runtime
            .spawn(async move { service.get_accounts().await })
            .await
            .context("get_accounts task failed")?
    }

    async fn get_cycles(&self) -> Result<Vec<Cycle>, ServiceError> {
        let service = self.service.clone();
        self.runtime
            .spawn(async move { service.get_cycles().await })
            .await
            .context("get_cycles task failed")?
    }

    async fn get_cycle(&self, q: &GetCycle) -> Result<Option<Cycle>, ServiceError> {
        let service = self.service.clone();
        let query = *q;
        self.runtime
            .spawn(async move { service.get_cycle(&query).await })
            .await
            .context("get_cycle task failed")?
    }

    async fn get_trades(&self, q: &GetTrades) -> Result<Vec<Trade>, ServiceError> {
        let service = self.service.clone();
        let query = *q;
        self.runtime
            .spawn(async move { service.get_trades(&query).await })
            .await
            .context("get_trades task failed")?
    }

    async fn get_setting(&self, q: &GetSetting) -> Result<Option<Setting>, ServiceError> {
        let service = self.service.clone();
        let query = q.clone();
        self.runtime
            .spawn(async move { service.get_setting(&query).await })
            .await
            .context("get_setting task failed")?
    }

    async fn next_service_event(&self) -> Option<ServiceEvent> {
        let handler = self.events_handler.clone();
        let mut task = JoinSet::new();
        task.spawn_on(async move { handler.next_event().await }, &self.runtime);
        task.join_next().await?.unwrap_or_else(|error| {
            error!(%error, "Cycle event task failed");
            None
        })
    }

    async fn get_si_public_collections(&self) -> Result<Vec<Collection>, SIError> {
        let client = self.si_service_client.clone();
        self.runtime
            .spawn(async move { client.get_public_collections().await })
            .await
            .context("get_si_public_collections task failed")?
    }

    async fn get_si_collections(&self) -> Result<Vec<Collection>, SIError> {
        let client = self.si_service_client.clone();
        self.runtime
            .spawn(async move { client.get_collections().await })
            .await
            .context("get_si_collections task failed")?
    }

    async fn get_si_spread_collections(
        &self,
        q: &GetSpreadCollections,
    ) -> Result<Vec<Collection>, SIError> {
        let client = self.si_service_client.clone();
        let query = q.clone();
        self.runtime
            .spawn(async move { client.get_spread_collections(&query).await })
            .await
            .context("get_si_spread_collections task failed")?
    }

    async fn get_si_spreads(&self, q: &GetSpreads) -> Result<Vec<Spread>, SIError> {
        let client = self.si_service_client.clone();
        let query = q.clone();
        self.runtime
            .spawn(async move { client.get_spreads(&query).await })
            .await
            .context("get_si_spreads task failed")?
    }

    async fn get_si_public_spreads(&self, q: &GetPublicSpreads) -> Result<Vec<Spread>, SIError> {
        let client = self.si_service_client.clone();
        let query = q.clone();
        self.runtime
            .spawn(async move { client.get_public_spreads(&query).await })
            .await
            .context("get_si_public_spreads task failed")?
    }

    async fn get_si_spread(&self, q: &GetSpread) -> Result<Option<Spread>, SIError> {
        let client = self.si_service_client.clone();
        let query = q.clone();
        self.runtime
            .spawn(async move { client.get_spread(&query).await })
            .await
            .context("get_si_spread task failed")?
    }

    async fn get_si_formula_history(
        &self,
        q: &GetFormulaHistory,
    ) -> Result<FormulaHistory, SIError> {
        let client = self.si_service_client.clone();
        let query = q.clone();
        self.runtime
            .spawn(async move { client.get_formula_history(&query).await })
            .await
            .context("get_si_formula_history task failed")?
    }

    async fn subscribe_si_spreads(&self, c: &SubscribeSpreads) -> Result<(), SIError> {
        let client = self.si_service_client.clone();
        let command = c.clone();
        self.runtime
            .spawn(async move { client.subscribe_spreads(&command).await })
            .await
            .context("subscribe_si_spreads task failed")?
    }

    async fn next_si_event(&self) -> Option<SIEvent> {
        let handler = self.si_events_handler.clone();
        // Dropping this future aborts the pending read instead of leaving a
        // detached task that could consume an event intended for the UI.
        let mut task = JoinSet::new();
        task.spawn_on(async move { handler.next_event().await }, &self.runtime);
        task.join_next().await?.unwrap_or_else(|error| {
            error!(%error, "SI event task failed");
            None
        })
    }
}

impl UIController {
    pub fn new(
        runtime: Handle,
        service: Arc<dyn Service>,
        events_handler: Arc<dyn EventsHandler>,
        si_service_client: Arc<dyn SIServiceClient>,
        si_events_handler: Arc<dyn SIServiceEventsHandler>,
    ) -> Self {
        Self {
            runtime,
            service,
            events_handler,
            si_service_client,
            si_events_handler,
        }
    }
}

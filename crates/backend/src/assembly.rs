use std::sync::Arc;

use anyhow::{Context, Result, anyhow, ensure};
use reqwest::Client;
use tokio::{sync::oneshot, task::JoinSet};
use url::Url;

use crate::{
    controllers::{
        asynchronous::{
            market_data_events_controller::MarketDataEventsController,
            trading_events_controller::TradingEventsController,
        },
        schedule::schedule_controller::ScheduleController,
        ui::ui_controller::UIController,
    },
    core::application::service_impl::ServiceImpl,
    infrastructure::{
        account_order_read_repository_impl::AccountOrderReadRepositoryImpl,
        account_order_write_repository_impl::AccountOrderWriteRepositoryImpl,
        api_key_inner_read_repository_impl::APIKeyInnerReadRepositoryImpl,
        api_key_read_repository_impl::APIKeyReadRepositoryImpl,
        api_key_write_repository_impl::APIKeyWriteRepositoryImpl,
        cycle_read_repository_impl::CycleReadRepositoryImpl,
        cycle_write_repository_impl::CycleWriteRepositoryImpl, db_impl::DB,
        events_pub_sub_impl::EventsPubSubImpl,
        setting_read_repository_impl::SettingReadRepositoryImpl,
        setting_write_repository_impl::SettingWriteRepositoryImpl,
        si_service::si_service_impl::SIServiceImpl,
        subscription_read_repository_impl::SubscriptionReadRepositoryImpl,
        subscription_write_repository_impl::SubscriptionWriteRepositoryImpl,
        trade_read_repository_impl::TradeReadRepositoryImpl,
        trade_write_repository_impl::TradeWriteRepositoryImpl,
        tradeapi::trade_api_impl::TradeAPIImpl,
    },
    shared::config::Config,
};

type BackendTasks = JoinSet<(&'static str, Result<()>)>;

/// Requests graceful shutdown of the backend.
pub struct ShutdownHandle {
    sender: oneshot::Sender<()>,
}

impl ShutdownHandle {
    pub fn shutdown(self) {
        let _ = self.sender.send(());
    }
}

/// Owns the assembled backend components.
pub struct Backend {
    shutdown: Option<ShutdownHandle>,
    shutdown_receiver: oneshot::Receiver<()>,
    trade_api: Arc<TradeAPIImpl>,
    si_service: Arc<SIServiceImpl>,
    market_data_events_controller: Arc<MarketDataEventsController>,
    trading_events_controller: Arc<TradingEventsController>,
    schedule_controller: Arc<ScheduleController>,
    pub ui_controller: Arc<UIController>,
}

impl Backend {
    /// Assembles components on the Tokio runtime that will run the backend.
    pub async fn new(database_url: &Url, log_dir_url: &Url) -> Result<Self> {
        let runtime = tokio::runtime::Handle::try_current()
            .context("backend initialization requires a Tokio runtime")?;
        ensure!(
            log_dir_url.scheme() == "file",
            "log directory URL must use the file scheme"
        );
        ensure!(
            log_dir_url.to_file_path().is_ok(),
            "invalid path in log directory URL"
        );
        let (shutdown_sender, shutdown_receiver) = oneshot::channel();
        let config = Arc::new(Config::new());
        let db = Arc::new(DB::new(database_url).await?);
        let api_key_write_repo = Arc::new(APIKeyWriteRepositoryImpl::new());
        let api_key_read_repo = Arc::new(APIKeyReadRepositoryImpl::new());
        let api_key_inner_read_repo = Arc::new(APIKeyInnerReadRepositoryImpl::new());
        let account_order_write_repo = Arc::new(AccountOrderWriteRepositoryImpl::new(db.clone()));
        let account_order_read_repo = Arc::new(AccountOrderReadRepositoryImpl::new(db.clone()));
        let cycle_write_repo = Arc::new(CycleWriteRepositoryImpl::new(db.clone()));
        let cycle_read_repo = Arc::new(CycleReadRepositoryImpl::new(db.clone()));
        let subscription_write_repo = Arc::new(SubscriptionWriteRepositoryImpl::new(db.clone()));
        let subscription_read_repo = Arc::new(SubscriptionReadRepositoryImpl::new(db.clone()));
        let trade_write_repo = Arc::new(TradeWriteRepositoryImpl::new(db.clone()));
        let trade_read_repo = Arc::new(TradeReadRepositoryImpl::new(db.clone()));
        let setting_write_repo = Arc::new(SettingWriteRepositoryImpl::new(db.clone()));
        let setting_read_repo = Arc::new(SettingReadRepositoryImpl::new(db.clone()));
        let ws_client = Arc::new(
            Client::builder()
                .build()
                .context("failed to create HTTP client")?,
        );

        let trade_api = Arc::new(TradeAPIImpl::new(
            config.clone(),
            api_key_inner_read_repo.clone(),
            account_order_read_repo,
        )?);
        let si_service = Arc::new(SIServiceImpl::new(
            config.clone(),
            ws_client,
            api_key_inner_read_repo,
        ));
        let event_pub_sub = Arc::new(EventsPubSubImpl::new(config));

        let service = Arc::new(
            ServiceImpl::new(
                api_key_write_repo,
                api_key_read_repo,
                account_order_write_repo,
                cycle_write_repo,
                cycle_read_repo,
                subscription_write_repo,
                subscription_read_repo,
                trade_write_repo,
                trade_read_repo,
                setting_write_repo,
                setting_read_repo,
                trade_api.clone(),
                si_service.clone(),
                event_pub_sub.clone(),
                log_dir_url,
            )
            .await?,
        );

        let market_data_events_controller = Arc::new(MarketDataEventsController::new(
            trade_api.clone(),
            service.clone(),
        ));

        let trading_events_controller = Arc::new(TradingEventsController::new(
            trade_api.clone(),
            service.clone(),
        ));

        let schedule_controller = Arc::new(ScheduleController::new(service.clone()));

        let ui_controller = Arc::new(UIController::new(
            runtime,
            service,
            event_pub_sub.clone(),
            si_service.clone(),
            si_service.clone(),
        ));

        Ok(Self {
            shutdown: Some(ShutdownHandle {
                sender: shutdown_sender,
            }),
            shutdown_receiver,
            trade_api,
            si_service,
            market_data_events_controller,
            trading_events_controller,
            schedule_controller,
            ui_controller,
        })
    }

    /// Takes the shutdown handle before moving the backend into a task.
    /// Returns `None` if the handle has already been taken.
    pub fn shutdown_handle(&mut self) -> Option<ShutdownHandle> {
        self.shutdown.take()
    }

    /// Runs background tasks until shutdown or a component failure.
    pub async fn run(self) -> Result<()> {
        let mut tasks = JoinSet::new();
        let authentication = self.trade_api.clone();
        tasks.spawn(async move {
            (
                "Trade API authentication",
                authentication.run_authentication().await,
            )
        });
        let trading = self.trade_api.clone();
        tasks.spawn(async move {
            (
                "Trade API trading stream",
                trading.run_trading_stream().await,
            )
        });
        tasks.spawn(async move {
            (
                "Trade API market data stream",
                self.trade_api.run_market_data_stream().await,
            )
        });
        tasks.spawn(async move {
            (
                "Trading events controller",
                self.trading_events_controller.run().await,
            )
        });
        tasks.spawn(async move {
            (
                "Market data events controller",
                self.market_data_events_controller.run().await,
            )
        });
        tasks.spawn(async move { ("SI service", self.si_service.run().await) });
        tasks.spawn(async move { ("Schedule controller", self.schedule_controller.run().await) });

        Self::supervise_backend(tasks, self.shutdown_receiver).await
    }

    async fn supervise_backend(
        mut tasks: BackendTasks,
        shutdown: oneshot::Receiver<()>,
    ) -> Result<()> {
        let result = tokio::select! {
            _ = shutdown => Ok(()),
            completed = tasks.join_next() => match completed {
                Some(Ok((name, Ok(())))) => Err(anyhow!("{name} stopped unexpectedly")),
                Some(Ok((name, Err(error)))) => Err(error.context(format!("{name} failed"))),
                Some(Err(error)) => Err(anyhow!(error).context("backend component task failed")),
                None => Err(anyhow!("no backend component tasks are running")),
            },
        };
        tasks.shutdown().await;
        result
    }
}

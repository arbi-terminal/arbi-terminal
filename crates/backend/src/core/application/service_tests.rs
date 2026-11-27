use std::sync::{
    Mutex as StdMutex,
    atomic::{AtomicUsize, Ordering},
};

use chrono::Duration;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::{
    core::{
        api::schema::commands::{
            AssetDescription as CreateAsset, Fee as CommandFee, OrderBookLevel,
        },
        application::ports::tradeapi::schema::{
            commands::CancelOrder,
            result::{Account, AssetParams, OrderState},
        },
    },
    shared::common::{OrderKind, Side, TradeDirection},
};

const ACCOUNT: &str = "account-a";
const TICKER: &str = "A@X";
const CYCLE_ID: Uuid = Uuid::from_u128(1);
const STORED_ID: Uuid = Uuid::from_u128(2);

#[tokio::test]
async fn diagnostic_archive_preserves_log_timestamps() {
    let directory = tempfile::tempdir().unwrap();
    let log_dir = directory.path().join("logs");
    fs::create_dir(&log_dir).unwrap();
    let log_path = log_dir.join("trading-terminal.log");
    fs::write(&log_path, b"test log\n").unwrap();
    let modified_seconds = 1_790_000_001_u32;
    let modified = UNIX_EPOCH + std::time::Duration::from_secs(modified_seconds.into());
    let log = File::options().write(true).open(&log_path).unwrap();
    log.set_times(fs::FileTimes::new().set_modified(modified))
        .unwrap();
    let metadata = log.metadata().unwrap();
    drop(log);
    let destination = directory.path().join("diagnostics отчёт #%.zip");
    let (mut service, _) = start_empty_service().await;
    service.log_dir_url = Url::from_directory_path(&log_dir).unwrap();

    service
        .save_diagnostic_data(&SaveDiagnosticData {
            url: Url::from_file_path(&destination).unwrap(),
        })
        .await
        .unwrap();

    let archive_file = File::open(destination).unwrap();
    let mut archive = zip::ZipArchive::new(archive_file).unwrap();
    let mut archived_log = archive.by_name("logs/trading-terminal.log").unwrap();
    let expected_dos_time = ZipDateTime::try_from(DateTime::<Local>::from(modified).naive_local());
    assert_eq!(
        archived_log.last_modified(),
        Some(expected_dos_time.unwrap())
    );
    if let (Ok(created), Ok(_)) = (metadata.created(), metadata.accessed()) {
        let unix_epoch_in_ticks = 116_444_736_000_000_000;
        let expected_modified = unix_epoch_in_ticks + u64::from(modified_seconds) * 10_000_000;
        let expected_created = unix_epoch_in_ticks
            + u64::try_from(created.duration_since(UNIX_EPOCH).unwrap().as_nanos() / 100).unwrap();
        assert!(archived_log.extra_data_fields().any(|field| matches!(
            field,
            zip::ExtraField::Ntfs(times)
                if times.mtime() == expected_modified && times.ctime() == expected_created
        )));
    } else {
        assert!(archived_log.extra_data_fields().any(|field| matches!(
            field,
            zip::ExtraField::ExtendedTimestamp(times) if times.mod_time() == Some(modified_seconds)
        )));
    }
    let mut contents = String::new();
    archived_log.read_to_string(&mut contents).unwrap();
    assert_eq!(contents, "test log\n");
}

#[tokio::test]
async fn diagnostic_archive_rejects_non_file_urls() {
    let (service, _) = start_empty_service().await;
    let error = service
        .save_diagnostic_data(&SaveDiagnosticData {
            url: Url::parse("https://localhost/diagnostics.zip").unwrap(),
        })
        .await
        .unwrap_err();

    let Error::Internal { source } = error else {
        panic!("expected an invalid diagnostic archive URL error");
    };
    assert_eq!(
        source.to_string(),
        "diagnostic archive URL must use the file scheme"
    );
}

#[tokio::test]
async fn startup_restores_subscriptions_and_clears_unpriced_open_pnl() {
    let mut cycle = stored_cycle();
    cycle.groups.values_mut().next().unwrap().opening_filled_qty = Decimal::ONE;
    let ports = Arc::new(TestPorts {
        stored_cycles: StdMutex::new(vec![cycle]),
        stored_subscriptions: StdMutex::new(vec![
            subscription(TICKER, [STORED_ID]),
            subscription("unused@X", []),
        ]),
        ..Default::default()
    });

    let service = ports.start().await.unwrap();

    let cycles = service.get_cycles().await.unwrap();
    assert_eq!(cycles.len(), 1);
    assert_eq!(cycles[0].id, STORED_ID);
    assert_eq!(cycles[0].open_pnl, None);
    assert_eq!(cycles[0].groups.values().next().unwrap().open_pnl, None);
    assert_eq!(subscribers(&service).await, HashSet::from([STORED_ID]));
    assert_eq!(
        ports.take_calls(),
        [
            Call::LoadCycles,
            Call::LoadSubscriptions,
            Call::Subscribe(TICKER.to_owned()),
        ]
    );
}

#[tokio::test]
async fn startup_preserves_cycle_read_error_and_stops_loading() {
    let ports = Arc::new(TestPorts {
        failure: Some(Failure::LoadCycles),
        ..Default::default()
    });

    let Err(error) = ports.start().await else {
        panic!("startup accepted a failed cycle read");
    };

    assert_eq!(
        error.to_string(),
        "failed to load cycles during service initialization"
    );
    assert_eq!(error.root_cause().to_string(), "cycle storage unavailable");
    assert_eq!(ports.take_calls(), [Call::LoadCycles]);
}

#[tokio::test]
async fn creating_a_cycle_persists_it_publishes_an_event_and_subscribes() {
    let (service, ports) = start_empty_service().await;

    service.create(&create_command()).await.unwrap();

    let cycle = service
        .get_cycle(&GetCycle { id: CYCLE_ID })
        .await
        .unwrap()
        .unwrap();
    assert_eq!(cycle.assets.len(), 1);
    let asset = &cycle.assets[0];
    assert!(asset.is_active);
    assert_eq!(asset.schedule_intervals.len(), 1);
    assert_eq!(asset.schedule_intervals[0].r#type, "CORE_TRADING");
    assert_eq!(subscribers(&service).await, HashSet::from([CYCLE_ID]));
    assert_eq!(
        ports.take_calls(),
        [
            Call::AssetParams(ACCOUNT.to_owned(), TICKER.to_owned()),
            Call::AssetSchedule(TICKER.to_owned()),
            Call::AddCycle(CYCLE_ID),
            Call::CycleUpdated(CYCLE_ID, CycleStatus::Active),
            Call::SaveSubscription(TICKER.to_owned(), HashSet::from([CYCLE_ID])),
            Call::Subscribe(TICKER.to_owned()),
        ]
    );
}

#[tokio::test]
async fn failed_cycle_write_skips_publication_and_subscription() {
    let ports = Arc::new(TestPorts {
        failure: Some(Failure::AddCycle),
        ..Default::default()
    });
    let service = ports.start().await.unwrap();
    ports.take_calls();

    let error = service.create(&create_command()).await.unwrap_err();

    let Error::Internal { source } = error else {
        panic!("expected an internal storage error");
    };
    assert_eq!(source.root_cause().to_string(), "cycle write failed");
    assert!(
        service
            .get_cycle(&GetCycle { id: CYCLE_ID })
            .await
            .unwrap()
            .is_none()
    );
    assert!(subscribers(&service).await.is_empty());
    assert_eq!(
        ports.take_calls(),
        [
            Call::AssetParams(ACCOUNT.to_owned(), TICKER.to_owned()),
            Call::AssetSchedule(TICKER.to_owned()),
            Call::AddCycle(CYCLE_ID),
        ]
    );
}

#[tokio::test]
async fn shared_order_book_stays_subscribed_until_the_last_cycle_is_deleted() {
    let mut existing = stored_cycle();
    existing.status = CycleStatus::Finished;
    let ports = Arc::new(TestPorts {
        stored_cycles: StdMutex::new(vec![existing]),
        stored_subscriptions: StdMutex::new(vec![subscription(TICKER, [STORED_ID])]),
        ..Default::default()
    });
    let service = ports.start().await.unwrap();
    ports.take_calls();

    service.create(&create_command()).await.unwrap();

    assert_eq!(
        subscribers(&service).await,
        HashSet::from([STORED_ID, CYCLE_ID])
    );
    assert_eq!(
        ports.take_calls(),
        [
            Call::AssetParams(ACCOUNT.to_owned(), TICKER.to_owned()),
            Call::AssetSchedule(TICKER.to_owned()),
            Call::AddCycle(CYCLE_ID),
            Call::CycleUpdated(CYCLE_ID, CycleStatus::Active),
            Call::SaveSubscription(TICKER.to_owned(), HashSet::from([STORED_ID, CYCLE_ID])),
        ]
    );

    service.delete(&Delete { id: STORED_ID }).await.unwrap();

    assert_eq!(subscribers(&service).await, HashSet::from([CYCLE_ID]));
    assert_eq!(
        ports.take_calls(),
        [
            Call::DeleteCycle(STORED_ID),
            Call::CycleDeleted(STORED_ID),
            Call::SaveSubscription(TICKER.to_owned(), HashSet::from([CYCLE_ID])),
        ]
    );

    service.delete(&Delete { id: CYCLE_ID }).await.unwrap();

    assert!(subscribers(&service).await.is_empty());
    assert!(service.get_cycles().await.unwrap().is_empty());
    assert_eq!(
        ports.take_calls(),
        [
            Call::DeleteCycle(CYCLE_ID),
            Call::CycleDeleted(CYCLE_ID),
            Call::DeleteSubscription(TICKER.to_owned()),
            Call::Unsubscribe(TICKER.to_owned()),
        ]
    );
}

#[tokio::test]
async fn snapshot_routes_a_market_order_and_registers_it_once() {
    let (service, ports) = start_empty_service().await;
    service.create(&create_command()).await.unwrap();
    ports.take_calls();

    service.update_on_order_book(&snapshot()).await.unwrap();

    let calls = ports.take_calls();
    let [Call::PlaceOrder(order), rest @ ..] = calls.as_slice() else {
        panic!("expected broker order placement, got {calls:?}");
    };
    assert_eq!(order.account_id, ACCOUNT);
    assert_eq!(order.trade_ticker, TICKER);
    assert_eq!(order.quantity, dec!(2));
    assert_eq!(order.side, Side::Buy);
    assert_eq!(order.order_type, OrderType::Market);
    assert_eq!(order.time_in_force, TimeInForce::Day);
    assert_eq!(
        rest,
        [
            Call::AddAccountOrder(ACCOUNT.to_owned(), "broker-1".to_owned(), TICKER.to_owned()),
            Call::UpdateCycle(CYCLE_ID, CycleStatus::Active),
            Call::CycleUpdated(CYCLE_ID, CycleStatus::Active),
        ]
    );

    service.update_on_order_book(&snapshot()).await.unwrap();

    assert!(
        !ports
            .take_calls()
            .iter()
            .any(|call| matches!(call, Call::PlaceOrder(_)))
    );
}

#[tokio::test]
async fn failed_placement_persists_failure_and_releases_its_subscription() {
    for placement in [Placement::Rejected, Placement::NotAuthenticated] {
        let ports = Arc::new(TestPorts {
            placement,
            ..Default::default()
        });
        let service = ports.start().await.unwrap();
        service.create(&create_command()).await.unwrap();
        ports.take_calls();

        let result = service.update_on_order_book(&snapshot()).await;

        match placement {
            Placement::Rejected => result.unwrap(),
            Placement::NotAuthenticated => {
                assert!(matches!(result, Err(Error::TradeAPINotAuthenticated)))
            }
            Placement::Accepted => unreachable!(),
        }
        assert!(subscribers(&service).await.is_empty());
        let calls = ports.take_calls();
        let [Call::PlaceOrder(_), rest @ ..] = calls.as_slice() else {
            panic!("expected a placement attempt, got {calls:?}");
        };
        assert_eq!(
            rest,
            [
                Call::UpdateCycle(CYCLE_ID, CycleStatus::Failed),
                Call::CycleUpdated(CYCLE_ID, CycleStatus::Failed),
                Call::DeleteSubscription(TICKER.to_owned()),
                Call::Unsubscribe(TICKER.to_owned()),
            ]
        );
    }
}

#[tokio::test]
async fn fill_from_the_matching_account_is_recorded_against_the_synthetic_order() {
    let (service, ports) = start_empty_service().await;
    service.create(&create_command()).await.unwrap();
    service.update_on_order_book(&snapshot()).await.unwrap();
    ports.take_calls();
    let cycle = service
        .get_cycle(&GetCycle { id: CYCLE_ID })
        .await
        .unwrap()
        .unwrap();
    let (&group_id, group) = cycle.groups.iter().next().unwrap();
    let order_id = *group.orders.keys().next().unwrap();

    let mut trade = fill("other-account", dec!(2));
    service.update_on_trade(&trade).await.unwrap();
    assert!(ports.take_calls().is_empty());

    trade.account_id = ACCOUNT.to_owned();
    service.update_on_trade(&trade).await.unwrap();

    assert_eq!(
        ports.take_calls(),
        [
            Call::AddTrade {
                cycle_id: CYCLE_ID,
                group_id,
                synthetic_order_id: order_id,
                trade_id: "fill-1".to_owned(),
                order_id: "broker-1".to_owned(),
                size: dec!(2),
            },
            Call::UpdateCycle(CYCLE_ID, CycleStatus::Active),
            Call::DeleteAccountOrder(ACCOUNT.to_owned(), "broker-1".to_owned()),
            Call::CycleUpdated(CYCLE_ID, CycleStatus::Active),
        ]
    );
}

#[tokio::test]
async fn canceling_an_order_routes_the_remainder_and_replaces_its_registration() {
    let (service, ports) = start_empty_service().await;
    service.create(&create_command()).await.unwrap();
    service.update_on_order_book(&snapshot()).await.unwrap();
    service
        .update_on_trade(&fill(ACCOUNT, Decimal::ONE))
        .await
        .unwrap();
    ports.take_calls();

    service
        .update_on_order_state(&UpdateOnOrderState {
            id: CYCLE_ID,
            order_id: "broker-1".to_owned(),
            status: OrderStatus::Canceled,
            order: CommandAccountOrderDescription {
                account_id: ACCOUNT.to_owned(),
                trade_ticker: TICKER.to_owned(),
            },
            transact_at: Utc::now(),
        })
        .await
        .unwrap();

    let calls = ports.take_calls();
    let [Call::PlaceOrder(replacement), rest @ ..] = calls.as_slice() else {
        panic!("expected replacement order placement, got {calls:?}");
    };
    assert_eq!(replacement.account_id, ACCOUNT);
    assert_eq!(replacement.trade_ticker, TICKER);
    assert_eq!(replacement.quantity, Decimal::ONE);
    assert_eq!(
        rest,
        [
            Call::AddAccountOrder(ACCOUNT.to_owned(), "broker-2".to_owned(), TICKER.to_owned()),
            Call::UpdateCycle(CYCLE_ID, CycleStatus::Active),
            Call::DeleteAccountOrder(ACCOUNT.to_owned(), "broker-1".to_owned()),
            Call::CycleUpdated(CYCLE_ID, CycleStatus::Active),
        ]
    );
}

#[tokio::test]
async fn key_changes_refresh_the_matching_client_after_storage() {
    let (service, ports) = start_empty_service().await;

    for key_type in [APIKeyType::FinamTradeAPI, APIKeyType::SIAPI] {
        service
            .save_api_key(&SaveAPIKey {
                key_type,
                api_key: "test-key".to_owned(),
            })
            .await
            .unwrap();
        service
            .delete_api_key(&DeleteAPIKey { key_type })
            .await
            .unwrap();

        assert_eq!(
            ports.take_calls(),
            [
                Call::SaveKey(key_type, "test-key".to_owned()),
                Call::RefreshAuthentication(key_type),
                Call::DeleteKey(key_type),
                Call::RefreshAuthentication(key_type),
            ]
        );
    }
}

#[tokio::test]
async fn failed_key_write_preserves_its_error_and_does_not_refresh() {
    let ports = Arc::new(TestPorts {
        failure: Some(Failure::SaveKey),
        ..Default::default()
    });
    let service = ports.start().await.unwrap();
    ports.take_calls();

    let error = service
        .save_api_key(&SaveAPIKey {
            key_type: APIKeyType::SIAPI,
            api_key: "test-key".to_owned(),
        })
        .await
        .unwrap_err();

    let Error::Internal { source } = error else {
        panic!("expected an internal key storage error");
    };
    assert_eq!(source.root_cause().to_string(), "key storage unavailable");
    assert_eq!(
        ports.take_calls(),
        [Call::SaveKey(APIKeyType::SIAPI, "test-key".to_owned())]
    );
}

// Fixtures and test implementations of the service's ports.

async fn start_empty_service() -> (ServiceImpl, Arc<TestPorts>) {
    let ports = Arc::new(TestPorts::default());
    let service = ports.start().await.unwrap();
    ports.take_calls();
    (service, ports)
}

fn create_command() -> Create {
    let fee = CommandFee {
        fix_per_unit: Decimal::ZERO,
        rate_per_unit: Decimal::ZERO,
    };
    Create {
        id: CYCLE_ID,
        spread_id: Uuid::from_u128(3),
        name: "Test cycle".to_owned(),
        direction: TradeDirection::Buy,
        trading_signal_formula: "{{A}}".to_owned(),
        opening_qty_limit: Decimal::ONE,
        asset_descriptions: vec![CreateAsset {
            account_id: ACCOUNT.to_owned(),
            ticker: "A".to_owned(),
            trade_ticker: TICKER.to_owned(),
            step_size: Decimal::ONE,
            tick_size: Decimal::ONE,
            tick_step_price_in_variation_margin_currency: None,
            synthetic_lot: Some(CommandSyntheticLot {
                size: dec!(2),
                is_direct: true,
                maker_fee: fee.clone(),
                taker_fee: fee,
            }),
        }],
        order_descriptions: vec![CommandOrderDescription {
            opder_kind: OrderKind::Open,
            price: dec!(100),
            qty: Decimal::ONE,
        }],
    }
}

fn stored_cycle() -> Cycle {
    let command = create_command();
    let asset = &command.asset_descriptions[0];
    Cycle::create(
        STORED_ID,
        command.spread_id,
        &command.name,
        command.direction,
        &command.trading_signal_formula,
        command.opening_qty_limit,
        &[AssetDescription {
            account_id: asset.account_id.clone(),
            ticker: asset.ticker.clone(),
            trade_ticker: asset.trade_ticker.clone(),
            step_size: asset.step_size,
            tick_size: asset.tick_size,
            tick_step_price_in_variation_margin_currency: None,
            synthetic_lot: asset.synthetic_lot.as_ref().map(Into::into),
            is_active: true,
            schedule_intervals: Vec::new(),
        }],
        &[(&command.order_descriptions[0]).into()],
    )
    .unwrap()
}

fn snapshot() -> UpdateOnOrderBook {
    UpdateOnOrderBook {
        id: CYCLE_ID,
        trade_ticker: TICKER.to_owned(),
        asks: vec![OrderBookLevel {
            price: dec!(99),
            quantity: dec!(10),
        }],
        bids: vec![OrderBookLevel {
            price: dec!(98),
            quantity: dec!(10),
        }],
        is_snapshot: true,
        timestamp: Utc::now(),
    }
}

fn fill(account: &str, size: Decimal) -> UpdateOnTrade {
    UpdateOnTrade {
        id: CYCLE_ID,
        trade_id: "fill-1".to_owned(),
        trade_ticker: TICKER.to_owned(),
        price: dec!(99),
        size,
        side: Side::Buy,
        timestamp: Utc::now(),
        order_id: "broker-1".to_owned(),
        account_id: account.to_owned(),
        comment: String::new(),
        accrued_interest: None,
        currency: "RUB".to_owned(),
        commission: None,
    }
}

async fn subscribers(service: &ServiceImpl) -> HashSet<Uuid> {
    service
        .get_subscription(&GetSubscription {
            trade_ticker: TICKER.to_owned(),
        })
        .await
}

fn subscription(trade_ticker: &str, cycle_ids: impl IntoIterator<Item = Uuid>) -> Subscription {
    Subscription {
        trade_ticker: trade_ticker.to_owned(),
        cycle_ids: cycle_ids.into_iter().collect(),
    }
}

#[derive(Debug, PartialEq)]
enum Call {
    LoadCycles,
    LoadSubscriptions,
    AssetParams(String, String),
    AssetSchedule(String),
    AddCycle(Uuid),
    UpdateCycle(Uuid, CycleStatus),
    DeleteCycle(Uuid),
    SaveSubscription(String, HashSet<Uuid>),
    DeleteSubscription(String),
    Subscribe(String),
    Unsubscribe(String),
    CycleUpdated(Uuid, CycleStatus),
    CycleDeleted(Uuid),
    PlaceOrder(PlaceOrder),
    AddAccountOrder(String, String, String),
    DeleteAccountOrder(String, String),
    AddTrade {
        cycle_id: Uuid,
        group_id: Uuid,
        synthetic_order_id: Uuid,
        trade_id: String,
        order_id: String,
        size: Decimal,
    },
    SaveKey(APIKeyType, String),
    DeleteKey(APIKeyType),
    RefreshAuthentication(APIKeyType),
}

#[derive(Clone, Copy, Default)]
enum Placement {
    #[default]
    Accepted,
    Rejected,
    NotAuthenticated,
}

#[derive(PartialEq)]
enum Failure {
    LoadCycles,
    AddCycle,
    SaveKey,
}

#[derive(Default)]
struct TestPorts {
    stored_cycles: StdMutex<Vec<Cycle>>,
    stored_subscriptions: StdMutex<Vec<Subscription>>,
    calls: StdMutex<Vec<Call>>,
    placement: Placement,
    order_number: AtomicUsize,
    failure: Option<Failure>,
}

impl TestPorts {
    async fn start(self: &Arc<Self>) -> anyhow::Result<ServiceImpl> {
        let log_dir_url = Url::from_directory_path(std::env::current_dir()?).unwrap();
        ServiceImpl::new(
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            &log_dir_url,
        )
        .await
    }

    fn record(&self, call: Call) {
        self.calls.lock().unwrap().push(call);
    }

    fn take_calls(&self) -> Vec<Call> {
        std::mem::take(&mut *self.calls.lock().unwrap())
    }
}

#[async_trait]
impl CycleReadRepository for TestPorts {
    async fn get_cycles(&self) -> anyhow::Result<Vec<Cycle>> {
        self.record(Call::LoadCycles);
        anyhow::ensure!(
            self.failure != Some(Failure::LoadCycles),
            "cycle storage unavailable"
        );
        Ok(std::mem::take(&mut *self.stored_cycles.lock().unwrap()))
    }

    async fn get_cycle(&self, _: Uuid) -> anyhow::Result<Option<Cycle>> {
        panic!("unexpected cycle repository lookup");
    }
}

#[async_trait]
impl CycleWriteRepository for TestPorts {
    async fn add(&self, cycle: &Cycle) -> anyhow::Result<()> {
        self.record(Call::AddCycle(cycle.id));
        anyhow::ensure!(
            self.failure != Some(Failure::AddCycle),
            "cycle write failed"
        );
        Ok(())
    }

    async fn update(&self, cycle: &Cycle) -> anyhow::Result<()> {
        self.record(Call::UpdateCycle(cycle.id, cycle.status));
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> anyhow::Result<()> {
        self.record(Call::DeleteCycle(id));
        Ok(())
    }
}

#[async_trait]
impl SubscriptionReadRepository for TestPorts {
    async fn get_all(&self) -> anyhow::Result<Vec<Subscription>> {
        self.record(Call::LoadSubscriptions);
        Ok(std::mem::take(
            &mut *self.stored_subscriptions.lock().unwrap(),
        ))
    }
}

#[async_trait]
impl SubscriptionWriteRepository for TestPorts {
    async fn add_or_update(&self, subscription: &Subscription) -> anyhow::Result<()> {
        self.record(Call::SaveSubscription(
            subscription.trade_ticker.clone(),
            subscription.cycle_ids.clone(),
        ));
        Ok(())
    }

    async fn delete(&self, trade_ticker: &str) -> anyhow::Result<()> {
        self.record(Call::DeleteSubscription(trade_ticker.to_owned()));
        Ok(())
    }
}

#[async_trait]
impl AccountOrderWriteRepository for TestPorts {
    async fn add(&self, order: &AccountOrder) -> anyhow::Result<()> {
        self.record(Call::AddAccountOrder(
            order.account_id.clone(),
            order.order_id.clone(),
            order.trade_ticker.clone(),
        ));
        Ok(())
    }

    async fn delete(&self, account_id: &str, order_id: &str) -> anyhow::Result<()> {
        self.record(Call::DeleteAccountOrder(
            account_id.to_owned(),
            order_id.to_owned(),
        ));
        Ok(())
    }
}

#[async_trait]
impl TradeWriteRepository for TestPorts {
    async fn add(&self, trade: &Trade) -> anyhow::Result<()> {
        self.record(Call::AddTrade {
            cycle_id: trade.cycle_id,
            group_id: trade.group_id,
            synthetic_order_id: trade.synthetic_order_id,
            trade_id: trade.trade_id.clone(),
            order_id: trade.order_id.clone(),
            size: trade.size,
        });
        Ok(())
    }
}

#[async_trait]
impl TradeReadRepository for TestPorts {
    async fn get_trades(&self, _: Uuid, _: Option<Uuid>) -> anyhow::Result<Vec<Trade>> {
        panic!("unexpected trade repository read");
    }
}

#[async_trait]
impl SettingReadRepository for TestPorts {
    async fn get_setting(&self, _: &str) -> anyhow::Result<Option<Setting>> {
        panic!("unexpected settings read");
    }
}

#[async_trait]
impl SettingWriteRepository for TestPorts {
    async fn save(&self, _: &Setting) -> anyhow::Result<()> {
        panic!("unexpected settings write");
    }
}

#[async_trait]
impl APIKeyReadRepository for TestPorts {
    async fn api_key_exists(&self, _: APIKeyType) -> anyhow::Result<bool> {
        panic!("unexpected key existence query");
    }
}

#[async_trait]
impl APIKeyWriteRepository for TestPorts {
    async fn save_api_key(&self, key: &APIKey) -> anyhow::Result<()> {
        self.record(Call::SaveKey(key.key_type, key.api_key.clone()));
        anyhow::ensure!(
            self.failure != Some(Failure::SaveKey),
            "key storage unavailable"
        );
        Ok(())
    }

    async fn delete_api_key(&self, key_type: APIKeyType) -> anyhow::Result<()> {
        self.record(Call::DeleteKey(key_type));
        Ok(())
    }
}

impl SIServiceInnerClient for TestPorts {
    fn refresh_authentication(&self) {
        self.record(Call::RefreshAuthentication(APIKeyType::SIAPI));
    }
}

impl EventPublisher for TestPorts {
    fn publish(&self, event: Event) -> anyhow::Result<()> {
        match event {
            Event::CycleUpdated(event) => self.record(Call::CycleUpdated(event.id, event.status)),
            Event::CycleDeleted(event) => self.record(Call::CycleDeleted(event.id)),
        }
        Ok(())
    }
}

#[async_trait]
impl TradeAPIClient for TestPorts {
    fn refresh_authentication(&self) {
        self.record(Call::RefreshAuthentication(APIKeyType::FinamTradeAPI));
    }

    fn subscribe_order_book(&self, command: &SubscribeOrderBook) -> anyhow::Result<()> {
        self.record(Call::Subscribe(command.trade_ticker.clone()));
        Ok(())
    }

    fn unsubscribe_order_book(&self, command: &UnsubscribeOrderBook) -> anyhow::Result<()> {
        self.record(Call::Unsubscribe(command.trade_ticker.clone()));
        Ok(())
    }

    async fn place_order(&self, command: &PlaceOrder) -> Result<OrderState, TradeAPIError> {
        self.record(Call::PlaceOrder(command.clone()));
        let status = match self.placement {
            Placement::Accepted => OrderStatus::New,
            Placement::Rejected => OrderStatus::Rejected,
            Placement::NotAuthenticated => return Err(TradeAPIError::NotAuthenticated),
        };
        let number = self.order_number.fetch_add(1, Ordering::Relaxed) + 1;
        Ok(OrderState {
            order_id: format!("broker-{number}"),
            exec_id: String::new(),
            status,
            transact_at: None,
            accept_at: None,
            withdraw_at: None,
            initial_quantity: Some(command.quantity),
            executed_quantity: None,
            remaining_quantity: Some(command.quantity),
            triggered_order_id: String::new(),
            status_description: None,
        })
    }

    async fn cancel_order(&self, _: &CancelOrder) -> Result<OrderState, TradeAPIError> {
        panic!("unexpected broker cancellation");
    }

    async fn get_accounts(&self) -> Result<Vec<Account>, TradeAPIError> {
        panic!("unexpected broker account query");
    }

    async fn get_asset_params(&self, query: &GetAssetParams) -> Result<AssetParams, TradeAPIError> {
        self.record(Call::AssetParams(
            query.account_id.clone(),
            query.trade_ticker.clone(),
        ));
        Ok(AssetParams {
            is_tradable: Some(true),
        })
    }

    async fn get_asset_schedule(
        &self,
        query: &GetAssetSchedule,
    ) -> Result<Vec<TradeAPIScheduleInterval>, TradeAPIError> {
        self.record(Call::AssetSchedule(query.trade_ticker.clone()));
        let now = Utc::now();
        Ok(["CORE_TRADING", "AUCTION"]
            .into_iter()
            .map(|kind| TradeAPIScheduleInterval {
                r#type: kind.to_owned(),
                start_time: now - Duration::days(1),
                end_time: now + Duration::days(1),
            })
            .collect())
    }
}

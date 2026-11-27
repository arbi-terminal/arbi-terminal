use anyhow::{Context, anyhow};
use async_trait::async_trait;
use chrono::{DateTime, Local, Utc};
use futures::future::join_all;
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{self, Read},
    path::Path,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{
    sync::{Mutex, RwLock},
    task::spawn_blocking,
};
use tracing::{error, warn};
use url::Url;
use uuid::Uuid;
use zip::{CompressionMethod, DateTime as ZipDateTime, ZipWriter, write::SimpleFileOptions};

use crate::shared::common::{
    APIKeyType, CycleStatus, ExecutingLegStatus, OrderStatus, OrderType, StopCondition,
    TimeInForce, ValidBefore,
};

use crate::core::{
    api::{
        schema::{
            commands::{
                AccountOrderDescription as CommandAccountOrderDescription, AddOrders,
                Commission as CommandComission, Create, Delete, DeleteAPIKey, DeleteOrder,
                OrderDescription as CommandOrderDescription, SaveAPIKey, SaveDiagnosticData,
                SaveSetting, SyntheticLot as CommandSyntheticLot, UpdateOnOrderBook,
                UpdateOnOrderState, UpdateOnTrade, UpdateOrder,
            },
            errors::Error,
            events::{CycleDeleted, CycleUpdated, Event},
            queries::{APIKeyExists, GetCycle, GetSetting, GetSubscription, GetTrades},
            results::{
                Account as ResultAccount, Asset as ResultAsset, Commission as ResultCommission,
                Cycle as ResultCycle, Fee as ResultFee, Group as ResultGroup, Order as ResultOrder,
                OrderBook as ResultOrderBook, ScheduleInterval as ResultScheduleInterval,
                Setting as ResultSetting, SyntheticLot as ResultSyntheticLot, Trade as ResultTrade,
            },
        },
        service::Service,
    },
    application::ports::{
        account_order_write_repository::AccountOrderWriteRepository,
        api_key_read_repository::APIKeyReadRepository,
        api_key_write_repository::APIKeyWriteRepository,
        cycle_read_repository::CycleReadRepository,
        cycle_write_repository::CycleWriteRepository,
        event_publisher::EventPublisher,
        setting_read_repository::SettingReadRepository,
        setting_write_repository::SettingWriteRepository,
        si_service_inner_client::SIServiceInnerClient,
        subscription_read_repository::SubscriptionReadRepository,
        subscription_write_repository::SubscriptionWriteRepository,
        trade_read_repository::TradeReadRepository,
        trade_write_repository::TradeWriteRepository,
        tradeapi::{
            schema::{
                commands::{PlaceOrder, SubscribeOrderBook, UnsubscribeOrderBook},
                errors::Error as TradeAPIError,
                queries::{GetAssetParams, GetAssetSchedule},
                result::ScheduleInterval as TradeAPIScheduleInterval,
            },
            trade_api_client::TradeAPIClient,
        },
    },
    domain::aggregates::{
        account_order::AccountOrder,
        api_key::APIKey,
        cycle::{
            AccountOrderDescription, Asset, AssetDescription, Cycle, CycleError, Fee, Group, Order,
            OrderBook, OrderDescription, ScheduleInterval, SyntheticLot,
        },
        setting::Setting,
        subscription::Subscription,
        trade::{Commission, Trade},
    },
};

pub struct ServiceImpl {
    account_order_write_repo: Arc<dyn AccountOrderWriteRepository>,
    api_key_write_repo: Arc<dyn APIKeyWriteRepository>,
    api_key_read_repo: Arc<dyn APIKeyReadRepository>,
    cycles: RwLock<HashMap<Uuid, Mutex<Cycle>>>,
    subscriptions: RwLock<HashMap<String, Mutex<Subscription>>>,
    cycle_write_repo: Arc<dyn CycleWriteRepository>,
    subscription_write_repo: Arc<dyn SubscriptionWriteRepository>,
    //subscription_read_repo: Arc<dyn SubscriptionReadRepository>,
    trade_write_repo: Arc<dyn TradeWriteRepository>,
    trade_read_repo: Arc<dyn TradeReadRepository>,
    setting_write_repo: Arc<dyn SettingWriteRepository>,
    setting_read_repo: Arc<dyn SettingReadRepository>,
    trade_api_client: Arc<dyn TradeAPIClient>,
    si_service_inner_client: Arc<dyn SIServiceInnerClient>,
    event_publisher: Arc<dyn EventPublisher>,
    log_dir_url: Url,
}

impl From<TradeAPIError> for Error {
    fn from(error: TradeAPIError) -> Self {
        match error {
            TradeAPIError::NotAuthenticated => Self::TradeAPINotAuthenticated,
            TradeAPIError::Internal { source } => Self::Internal { source },
        }
    }
}

impl From<CycleError> for Error {
    fn from(source: CycleError) -> Self {
        match source {
            source @ CycleError::InvalidFormula { .. } => Self::InvalidFormula {
                source: source.into(),
            },
            source @ CycleError::NoPositiveSyntheticLot => Self::NoPositiveSyntheticLot {
                source: source.into(),
            },
            source @ CycleError::AssetNotActive { .. } => Self::AssetNotActive {
                source: source.into(),
            },
            source @ CycleError::InvalidGroupQuantity { .. } => Self::InvalidGroupQuantity {
                source: source.into(),
            },
            source @ CycleError::OpeningQtyLimitExceeded { .. } => Self::OpeningQtyLimitExceeded {
                source: source.into(),
            },
            source @ CycleError::InvalidOrderQuantity { .. } => Self::InvalidOrderQuantity {
                source: source.into(),
            },
            source @ CycleError::InvalidSyntheticLotSize { .. } => Self::InvalidSyntheticLotSize {
                source: source.into(),
            },
            source @ CycleError::InvalidCycleStatus { .. } => Self::InvalidCycleStatus {
                source: source.into(),
            },
            source @ CycleError::GroupNotFound { .. } => Self::GroupNotFound {
                source: source.into(),
            },
            source @ CycleError::OrderNotFound { .. } => Self::OrderNotFound {
                source: source.into(),
            },
            source @ CycleError::InvalidOrderStatus { .. } => Self::InvalidOrderStatus {
                source: source.into(),
            },
            source @ CycleError::OrderKindMismatch { .. } => Self::OrderKindMismatch {
                source: source.into(),
            },
            source @ CycleError::AssetNotFound { .. } => Self::AssetNotFound {
                source: source.into(),
            },
            source @ CycleError::NoExecutingLot => Self::NoExecutingLot {
                source: source.into(),
            },
            source @ CycleError::LegNotFound { .. } => Self::LegNotFound {
                source: source.into(),
            },
            source @ CycleError::InvalidLegStatus { .. } => Self::InvalidLegStatus {
                source: source.into(),
            },
            source @ CycleError::OrderIdMismatch { .. } => Self::OrderIdMismatch {
                source: source.into(),
            },
            source @ CycleError::TradeAlreadyAccounted { .. } => Self::TradeAlreadyAccounted {
                source: source.into(),
            },
        }
    }
}

impl Event {
    fn cycle_updated(cycle: &Cycle, now: DateTime<Utc>) -> Self {
        let assets = cycle.assets.values().map(Into::into).collect();

        Event::CycleUpdated(CycleUpdated {
            id: cycle.id,
            assets,
            is_ready: cycle.is_ready,
            status: cycle.status,
            open_pnl: cycle.open_pnl,
            closed_pnl: cycle.closed_pnl,
            groups: cycle
                .groups
                .iter()
                .map(|(id, group)| (*id, group.into()))
                .collect(),
            timestamp: now,
        })
    }

    fn cycle_deleted(id: Uuid, now: DateTime<Utc>) -> Self {
        Event::CycleDeleted(CycleDeleted { id, timestamp: now })
    }
}

impl From<Setting> for ResultSetting {
    fn from(setting: Setting) -> Self {
        Self {
            key: setting.key,
            description: setting.description,
        }
    }
}

impl From<&CommandComission> for Commission {
    fn from(commission: &CommandComission) -> Self {
        Self {
            value: commission.value,
            currency: commission.currency.clone(),
        }
    }
}

impl From<&Commission> for ResultCommission {
    fn from(commission: &Commission) -> Self {
        Self {
            value: commission.value,
            currency: commission.currency.clone(),
        }
    }
}

impl From<&Trade> for ResultTrade {
    fn from(trade: &Trade) -> Self {
        Self {
            id: trade.id,
            cycle_id: trade.cycle_id,
            synthetic_order_id: trade.synthetic_order_id,
            group_id: trade.group_id,
            trade_id: trade.trade_id.clone(),
            trade_ticker: trade.trade_ticker.clone(),
            price: trade.price,
            size: trade.size,
            side: trade.side,
            timestamp: trade.timestamp,
            order_id: trade.order_id.clone(),
            account_id: trade.account_id.clone(),
            comment: trade.comment.clone(),
            accrued_interest: trade.accrued_interest,
            currency: trade.currency.clone(),
            commission: trade.commission.as_ref().map(Into::into),
        }
    }
}

impl From<&CommandSyntheticLot> for SyntheticLot {
    fn from(synthetic_lot: &CommandSyntheticLot) -> Self {
        Self {
            size: synthetic_lot.size,
            is_direct: synthetic_lot.is_direct,
            maker_fee: Fee {
                fix_per_unit: synthetic_lot.maker_fee.fix_per_unit,
                rate_per_unit: synthetic_lot.maker_fee.rate_per_unit,
            },
            taker_fee: Fee {
                fix_per_unit: synthetic_lot.taker_fee.fix_per_unit,
                rate_per_unit: synthetic_lot.taker_fee.rate_per_unit,
            },
        }
    }
}

impl From<&SyntheticLot> for ResultSyntheticLot {
    fn from(synthetic_lot: &SyntheticLot) -> Self {
        Self {
            size: synthetic_lot.size,
            is_direct: synthetic_lot.is_direct,
            maker_fee: ResultFee {
                fix_per_unit: synthetic_lot.maker_fee.fix_per_unit,
                rate_per_unit: synthetic_lot.maker_fee.rate_per_unit,
            },
            taker_fee: ResultFee {
                fix_per_unit: synthetic_lot.taker_fee.fix_per_unit,
                rate_per_unit: synthetic_lot.taker_fee.rate_per_unit,
            },
        }
    }
}

impl From<&CommandOrderDescription> for OrderDescription {
    fn from(order: &CommandOrderDescription) -> Self {
        Self {
            order_kind: order.opder_kind,
            price: order.price,
            qty: order.qty,
        }
    }
}

impl From<&CommandAccountOrderDescription> for AccountOrderDescription {
    fn from(order: &CommandAccountOrderDescription) -> Self {
        Self {
            account_id: order.account_id.clone(),
            trade_ticker: order.trade_ticker.clone(),
        }
    }
}

impl From<&Order> for ResultOrder {
    fn from(order: &Order) -> Self {
        Self {
            id: order.id,
            number: order.number,
            opder_kind: order.order_kind,
            qty: order.qty,
            price: order.price,
            status: order.status,
            filled_qty: order.filled_qty,
            avg_fill_spread: order.avg_fill_spread,
            filled_amount: order.filled_amount,
            fill_fees: order.fill_fees,
        }
    }
}

impl From<&Group> for ResultGroup {
    fn from(group: &Group) -> Self {
        Self {
            id: group.id,
            number: group.number,
            orders: group
                .orders
                .iter()
                .map(|(id, order)| (*id, order.into()))
                .collect(),
            opening_qty: group.opening_qty,
            opening_filled_qty: group.opening_filled_qty,
            take_profit_qty: group.take_profit_qty,
            take_profit_filled_qty: group.take_profit_filled_qty,
            stop_loss_qty: group.stop_loss_qty,
            stop_loss_filled_qty: group.stop_loss_filled_qty,
            open_pnl: group.open_pnl,
            closed_pnl: group.closed_pnl,
        }
    }
}

impl From<&OrderBook> for ResultOrderBook {
    fn from(book: &OrderBook) -> Self {
        Self {
            asks: book.asks.clone(),
            bids: book.bids.clone(),
            timestamp: book.timestamp,
        }
    }
}

impl From<&Asset> for ResultAsset {
    fn from(asset: &Asset) -> Self {
        Self {
            account_id: asset.account_id.clone(),
            ticker: asset.ticker.clone(),
            trade_ticker: asset.trade_ticker.clone(),
            step_size: asset.step_size,
            tick_size: asset.tick_size,
            tick_step_price_in_variation_margin_currency: asset
                .tick_step_price_in_variation_margin_currency,
            synthetic_lot: asset.synthetic_lot.as_ref().map(Into::into),
            is_active: asset.is_active,
            schedule_intervals: asset.schedule_intervals.iter().map(Into::into).collect(),
            order_book: asset.order_book.as_ref().map(Into::into),
        }
    }
}

impl From<&TradeAPIScheduleInterval> for ScheduleInterval {
    fn from(interval: &TradeAPIScheduleInterval) -> Self {
        Self {
            r#type: interval.r#type.clone(),
            start_time: interval.start_time,
            end_time: interval.end_time,
        }
    }
}

impl From<&ScheduleInterval> for ResultScheduleInterval {
    fn from(interval: &ScheduleInterval) -> Self {
        Self {
            r#type: interval.r#type.clone(),
            start_time: interval.start_time,
            end_time: interval.end_time,
        }
    }
}

impl From<&Cycle> for ResultCycle {
    fn from(cycle: &Cycle) -> Self {
        ResultCycle {
            id: cycle.id,
            spread_id: cycle.spread_id,
            name: cycle.name.clone(),
            direction: cycle.direction,
            trading_signal_formula: cycle.trading_signal_formula.clone(),
            opening_qty_limit: cycle.opening_qty_limit,
            assets: cycle.assets.values().map(Into::into).collect(),
            ast: cycle.ast.clone(),
            is_ready: cycle.is_ready,
            status: cycle.status,
            open_pnl: cycle.open_pnl,
            closed_pnl: cycle.closed_pnl,
            groups: cycle
                .groups
                .iter()
                .map(|(id, group)| (*id, group.into()))
                .collect(),
            created: cycle.created,
        }
    }
}

#[async_trait]
impl Service for ServiceImpl {
    async fn save_api_key(&self, c: &SaveAPIKey) -> Result<(), Error> {
        async {
            let api_key = APIKey::new(c.key_type, c.api_key.clone());
            self.api_key_write_repo.save_api_key(&api_key).await?;
            match c.key_type {
                APIKeyType::FinamTradeAPI => self.trade_api_client.refresh_authentication(),
                APIKeyType::SIAPI => self.si_service_inner_client.refresh_authentication(),
            }
            Ok(())
        }
        .await
        .inspect_err(|error| {
            if let Error::Internal { source } = error {
                error!(
                    error = %format_args!("{source:#}"),
                    "save_api_key failed"
                );
            }
        })
    }

    async fn delete_api_key(&self, c: &DeleteAPIKey) -> Result<(), Error> {
        async {
            self.api_key_write_repo.delete_api_key(c.key_type).await?;
            match c.key_type {
                APIKeyType::FinamTradeAPI => self.trade_api_client.refresh_authentication(),
                APIKeyType::SIAPI => self.si_service_inner_client.refresh_authentication(),
            }
            Ok(())
        }
        .await
        .inspect_err(|error| {
            if let Error::Internal { source } = error {
                error!(
                    error = %format_args!("{source:#}"),
                    "delete_api_key failed"
                );
            }
        })
    }

    async fn create(&self, c: &Create) -> Result<(), Error> {
        async {
            let mut asset_descriptions = Vec::with_capacity(c.asset_descriptions.len());
            for asset in &c.asset_descriptions {
                let params = self
                    .trade_api_client
                    .get_asset_params(&GetAssetParams {
                        account_id: asset.account_id.clone(),
                        trade_ticker: asset.trade_ticker.clone(),
                    })
                    .await?;
                let schedule_intervals = self
                    .trade_api_client
                    .get_asset_schedule(&GetAssetSchedule {
                        trade_ticker: asset.trade_ticker.clone(),
                    })
                    .await?;
                asset_descriptions.push(AssetDescription {
                    account_id: asset.account_id.clone(),
                    ticker: asset.ticker.clone(),
                    trade_ticker: asset.trade_ticker.clone(),
                    step_size: asset.step_size,
                    tick_size: asset.tick_size,
                    tick_step_price_in_variation_margin_currency: asset
                        .tick_step_price_in_variation_margin_currency,
                    synthetic_lot: asset.synthetic_lot.as_ref().map(Into::into),
                    is_active: params.is_tradable == Some(true),
                    schedule_intervals: schedule_intervals
                        .iter()
                        .filter(|interval| {
                            matches!(
                                interval.r#type.as_str(),
                                "EARLY_TRADING" | "CORE_TRADING" | "LATE_TRADING"
                            )
                        })
                        .map(Into::into)
                        .collect(),
                });
            }

            let mut cycles_write_guard = self.cycles.write().await;

            if cycles_write_guard.contains_key(&c.id) {
                return Err(Error::CycleAlreadyExists);
            }

            for cycle in cycles_write_guard.values() {
                let cycle = cycle.lock().await;
                if cycle.status != CycleStatus::Active {
                    continue;
                }
                if c.asset_descriptions
                    .iter()
                    .any(|asset| cycle.assets.contains_key(&asset.trade_ticker))
                {
                    return Err(Error::AssetAlreadyInUse);
                }
            }

            let cycle = Cycle::create(
                c.id,
                c.spread_id,
                &c.name,
                c.direction,
                &c.trading_signal_formula,
                c.opening_qty_limit,
                &asset_descriptions,
                &c.order_descriptions
                    .iter()
                    .map(|order| order.into())
                    .collect::<Vec<_>>(),
            )?;

            if cycle.is_persistence_needed {
                self.cycle_write_repo.add(&cycle).await?;
            };

            if cycle.is_event_needed {
                let now = Utc::now();
                let event = Event::cycle_updated(&cycle, now);

                self.event_publisher.publish(event)?;
            };

            let mut subscriptions_write_guard = self.subscriptions.write().await;

            for trade_ticker in cycle.assets.keys() {
                if subscriptions_write_guard.contains_key(trade_ticker) {
                    let mut s = subscriptions_write_guard
                        .get(trade_ticker)
                        .unwrap()
                        .lock()
                        .await;
                    s.add(c.id);

                    self.subscription_write_repo.add_or_update(&s).await?;
                } else {
                    let mut s = Subscription::new(trade_ticker.clone());
                    s.add(c.id);

                    self.subscription_write_repo.add_or_update(&s).await?;

                    subscriptions_write_guard.insert(trade_ticker.clone(), Mutex::new(s));

                    self.trade_api_client
                        .subscribe_order_book(&SubscribeOrderBook {
                            trade_ticker: trade_ticker.clone(),
                        })?;
                };
            }

            cycles_write_guard.insert(c.id, Mutex::new(cycle));

            Ok(())
        }
        .await
        .inspect_err(|error| {
            if let Error::Internal { source } = error {
                error!(
                    error = %format_args!("{source:#}"),
                    "create failed"
                );
            }
        })
    }

    async fn delete(&self, c: &Delete) -> Result<(), Error> {
        async {
            let mut cycles_write_guard = self.cycles.write().await;

            if let Some(cycle) = cycles_write_guard.get(&c.id) {
                let cycle = cycle.lock().await;

                if let Some(lot) = &cycle.active_lot {
                    for (trade_ticker, leg) in &lot.legs {
                        if let Some(order_id) = &leg.order_id {
                            self.account_order_write_repo
                                .delete(&cycle.assets[trade_ticker].account_id, order_id)
                                .await?;
                        }
                    }
                }

                self.cycle_write_repo.delete(cycle.id).await?;

                let now = Utc::now();
                let event = Event::cycle_deleted(c.id, now);

                self.event_publisher.publish(event)?;

                let mut subscriptions_write_guard = self.subscriptions.write().await;

                for trade_ticker in cycle.assets.keys() {
                    if subscriptions_write_guard.contains_key(trade_ticker) {
                        let mut s = subscriptions_write_guard
                            .get(trade_ticker)
                            .unwrap()
                            .lock()
                            .await;
                        s.delete(c.id);

                        if s.cycle_ids.is_empty() {
                            self.subscription_write_repo.delete(trade_ticker).await?;

                            self.trade_api_client.unsubscribe_order_book(
                                &UnsubscribeOrderBook {
                                    trade_ticker: trade_ticker.clone(),
                                },
                            )?;

                            drop(s);
                            subscriptions_write_guard.remove(trade_ticker);
                        } else {
                            self.subscription_write_repo.add_or_update(&s).await?;
                        };
                    };
                }

                drop(cycle);
                cycles_write_guard.remove(&c.id);

                Ok(())
            } else {
                Err(Error::CycleNotFound)
            }
        }
        .await
        .inspect_err(|error| {
            if let Error::Internal { source } = error {
                error!(
                    error = %format_args!("{source:#}"),
                    "delete failed"
                );
            }
        })
    }

    async fn add_orders(&self, c: &AddOrders) -> Result<(), Error> {
        async {
            let cycle_read_guard = self.cycles.read().await;

            if cycle_read_guard.contains_key(&c.id) {
                let mut cycle = cycle_read_guard.get(&c.id).unwrap().lock().await;
                cycle.add_orders(
                    c.group_id,
                    &c.order_descriptions
                        .iter()
                        .map(|order| order.into())
                        .collect::<Vec<_>>(),
                )?;

                if cycle.is_persistence_needed {
                    self.cycle_write_repo.update(&cycle).await?;
                };

                if cycle.is_event_needed {
                    let now = Utc::now();
                    let event = Event::cycle_updated(&cycle, now);

                    self.event_publisher.publish(event)?;
                };

                Ok(())
            } else {
                Err(Error::CycleNotFound)
            }
        }
        .await
        .inspect_err(|error| {
            if let Error::Internal { source } = error {
                error!(
                    error = %format_args!("{source:#}"),
                    "add_orders failed"
                );
            }
        })
    }

    async fn delete_order(&self, c: &DeleteOrder) -> Result<(), Error> {
        async {
            let cycle_read_guard = self.cycles.read().await;

            if cycle_read_guard.contains_key(&c.id) {
                let mut cycle = cycle_read_guard.get(&c.id).unwrap().lock().await;
                cycle.delete_order(c.group_id, c.order_id)?;

                if cycle.is_persistence_needed {
                    self.cycle_write_repo.update(&cycle).await?;
                };

                if cycle.is_event_needed {
                    let now = Utc::now();
                    let event = Event::cycle_updated(&cycle, now);

                    self.event_publisher.publish(event)?;
                };

                if cycle.status == CycleStatus::Finished {
                    let mut subscriptions_write_guard = self.subscriptions.write().await;

                    for trade_ticker in cycle.assets.keys() {
                        let mut s = subscriptions_write_guard
                            .get(trade_ticker)
                            .unwrap()
                            .lock()
                            .await;
                        s.delete(c.id);

                        if s.cycle_ids.is_empty() {
                            self.subscription_write_repo.delete(trade_ticker).await?;

                            self.trade_api_client.unsubscribe_order_book(
                                &UnsubscribeOrderBook {
                                    trade_ticker: trade_ticker.clone(),
                                },
                            )?;

                            drop(s);
                            subscriptions_write_guard.remove(trade_ticker);
                        } else {
                            self.subscription_write_repo.add_or_update(&s).await?;
                        };
                    }
                }

                Ok(())
            } else {
                Err(Error::CycleNotFound)
            }
        }
        .await
        .inspect_err(|error| {
            if let Error::Internal { source } = error {
                error!(
                    error = %format_args!("{source:#}"),
                    "delete_order failed"
                );
            }
        })
    }

    async fn update_order(&self, c: &UpdateOrder) -> Result<(), Error> {
        async {
            let cycle_read_guard = self.cycles.read().await;

            if cycle_read_guard.contains_key(&c.id) {
                let mut cycle = cycle_read_guard.get(&c.id).unwrap().lock().await;
                cycle.update_order(c.group_id, c.order_id, (&c.order_description).into())?;

                if cycle.is_persistence_needed {
                    self.cycle_write_repo.update(&cycle).await?;
                };

                if cycle.is_event_needed {
                    let now = Utc::now();
                    let event = Event::cycle_updated(&cycle, now);

                    self.event_publisher.publish(event)?;
                };

                Ok(())
            } else {
                Err(Error::CycleNotFound)
            }
        }
        .await
        .inspect_err(|error| {
            if let Error::Internal { source } = error {
                error!(
                    error = %format_args!("{source:#}"),
                    "update_order failed"
                );
            }
        })
    }

    async fn update_on_order_book(&self, c: &UpdateOnOrderBook) -> Result<(), Error> {
        async {
            let cycles_read_guard = self.cycles.read().await;

            if cycles_read_guard.contains_key(&c.id) {
                let mut cycle = cycles_read_guard.get(&c.id).unwrap().lock().await;

                let asks: Vec<_> = c
                    .asks
                    .iter()
                    .map(|level| (level.price, level.quantity))
                    .collect();
                let bids: Vec<_> = c
                    .bids
                    .iter()
                    .map(|level| (level.price, level.quantity))
                    .collect();
                cycle.update_on_order_book(
                    &c.trade_ticker,
                    &asks,
                    &bids,
                    c.is_snapshot,
                    c.timestamp,
                )?;

                let mut placement_error = None;
                if let Some(lot) = &cycle.active_lot {
                    let assets = &cycle.assets;
                    let placements = lot
                        .legs
                        .iter()
                        .filter(|(_, leg)| leg.status == ExecutingLegStatus::New)
                        .map(|(trade_ticker, leg)| async move {
                            let account_id = &assets[trade_ticker].account_id;
                            let created = Utc::now();
                            let result = self
                                .trade_api_client
                                .place_order(&PlaceOrder {
                                    account_id: account_id.clone(),
                                    trade_ticker: trade_ticker.clone(),
                                    quantity: leg.order_qty,
                                    side: leg.side,
                                    order_type: OrderType::Market,
                                    time_in_force: TimeInForce::Day,
                                    limit_price: None,
                                    stop_price: None,
                                    stop_condition: StopCondition::Unspecified,
                                    legs: Vec::new(),
                                    client_order_id: leg.client_order_id.clone(),
                                    valid_before: ValidBefore::Unspecified,
                                    comment: String::new(),
                                })
                                .await;
                            (trade_ticker.clone(), created, result)
                        });
                    let results = join_all(placements).await;
                    for (trade_ticker, created, result) in results {
                        match result {
                            Ok(response)
                                if !matches!(
                                    response.status,
                                    OrderStatus::Rejected
                                        | OrderStatus::Failed
                                        | OrderStatus::DeniedByBroker
                                        | OrderStatus::RejectedByExchange
                                ) =>
                            {
                                let account_order = AccountOrder::new(
                                    cycle.assets[&trade_ticker].account_id.clone(),
                                    response.order_id.clone(),
                                    trade_ticker.clone(),
                                    created,
                                );
                                cycle.update_on_order_placed(&trade_ticker, response.order_id)?;
                                self.account_order_write_repo.add(&account_order).await?;
                            }
                            result => {
                                match result {
                                    Ok(response) => {
                                        warn!(
                                            cycle_id = %c.id,
                                            %trade_ticker,
                                            status = ?response.status,
                                            description = ?response.status_description,
                                            "Order placement rejected"
                                        );
                                    }
                                    Err(error) => {
                                        warn!(
                                            cycle_id = %c.id,
                                            %trade_ticker,
                                            error = %format_args!("{error:#}"),
                                            "Order placement failed"
                                        );
                                        if matches!(error, TradeAPIError::NotAuthenticated) {
                                            placement_error = Some(Error::from(error));
                                        }
                                    }
                                }
                                cycle.update_on_order_placement_failed(&trade_ticker)?;
                            }
                        }
                    }
                }

                if cycle.is_persistence_needed {
                    self.cycle_write_repo.update(&cycle).await?;
                };

                if cycle.is_event_needed {
                    let now = Utc::now();
                    let event = Event::cycle_updated(&cycle, now);

                    self.event_publisher.publish(event)?;
                };

                if cycle.status == CycleStatus::Failed {
                    warn!(cycle_id = %c.id, "Cycle failed");
                    let mut subscriptions_write_guard = self.subscriptions.write().await;

                    for trade_ticker in cycle.assets.keys() {
                        let mut s = subscriptions_write_guard
                            .get(trade_ticker)
                            .unwrap()
                            .lock()
                            .await;
                        s.delete(c.id);

                        if s.cycle_ids.is_empty() {
                            self.subscription_write_repo.delete(trade_ticker).await?;

                            self.trade_api_client.unsubscribe_order_book(
                                &UnsubscribeOrderBook {
                                    trade_ticker: trade_ticker.clone(),
                                },
                            )?;

                            drop(s);
                            subscriptions_write_guard.remove(trade_ticker);
                        } else {
                            self.subscription_write_repo.add_or_update(&s).await?;
                        };
                    }
                }

                placement_error.map_or(Ok(()), Err)
            } else {
                Err(Error::CycleNotFound)
            }
        }
        .await
        .inspect_err(|error| match error {
            Error::Internal { source } => {
                error!(
                    error = %format_args!("{source:#}"),
                    "update_on_order_book failed"
                );
            }
            _ => warn!(cycle_id = %c.id, ?error, "update_on_order_book rejected"),
        })
    }

    async fn update_on_trade(&self, c: &UpdateOnTrade) -> Result<(), Error> {
        async {
            let cycle_read_guard = self.cycles.read().await;

            if cycle_read_guard.contains_key(&c.id) {
                let mut cycle = cycle_read_guard.get(&c.id).unwrap().lock().await;
                if cycle
                    .assets
                    .get(&c.trade_ticker)
                    .is_some_and(|asset| asset.account_id != c.account_id)
                {
                    return Ok(());
                }
                if let Some((group_id, synthetic_order_id)) = cycle
                    .active_lot
                    .as_ref()
                    .map(|lot| (lot.group_id, lot.synthetic_order_id))
                {
                    cycle.update_on_trade(
                        c.trade_id.clone(),
                        c.trade_ticker.clone(),
                        c.price,
                        c.size,
                        c.timestamp,
                        c.order_id.clone(),
                    )?;

                    let trade = Trade::new(
                        c.id,
                        group_id,
                        synthetic_order_id,
                        &c.trade_id,
                        &c.trade_ticker,
                        c.price,
                        c.size,
                        c.side,
                        c.timestamp,
                        &c.order_id,
                        &c.account_id,
                        &c.comment,
                        c.accrued_interest,
                        &c.currency,
                        c.commission.as_ref().map(Into::into),
                    );

                    self.trade_write_repo.add(&trade).await?;

                    if cycle.is_persistence_needed {
                        self.cycle_write_repo.update(&cycle).await?;
                    };

                    let order_completed = cycle.active_lot.as_ref().is_none_or(|lot| {
                        let leg = &lot.legs[&c.trade_ticker];
                        leg.order_filled_qty == leg.order_qty
                    });
                    if order_completed {
                        self.account_order_write_repo
                            .delete(&cycle.assets[&c.trade_ticker].account_id, &c.order_id)
                            .await?;
                    }

                    if cycle.is_event_needed {
                        let now = Utc::now();
                        let event = Event::cycle_updated(&cycle, now);

                        self.event_publisher.publish(event)?;
                    };

                    if cycle.status == CycleStatus::Finished {
                        let mut subscriptions_write_guard = self.subscriptions.write().await;

                        for trade_ticker in cycle.assets.keys() {
                            let mut s = subscriptions_write_guard
                                .get(trade_ticker)
                                .unwrap()
                                .lock()
                                .await;
                            s.delete(c.id);

                            if s.cycle_ids.is_empty() {
                                self.subscription_write_repo.delete(trade_ticker).await?;

                                self.trade_api_client.unsubscribe_order_book(
                                    &UnsubscribeOrderBook {
                                        trade_ticker: trade_ticker.clone(),
                                    },
                                )?;

                                drop(s);
                                subscriptions_write_guard.remove(trade_ticker);
                            } else {
                                self.subscription_write_repo.add_or_update(&s).await?;
                            };
                        }
                    }
                }

                Ok(())
            } else {
                Err(Error::CycleNotFound)
            }
        }
        .await
        .inspect_err(|error| match error {
            Error::Internal { source } => {
                error!(
                    error = %format_args!("{source:#}"),
                    "update_on_trade failed"
                );
            }
            _ => warn!(cycle_id = %c.id, ?error, "update_on_trade rejected"),
        })
    }

    async fn update_on_order_state(&self, c: &UpdateOnOrderState) -> Result<(), Error> {
        async {
            let cycles_read_guard = self.cycles.read().await;

            if cycles_read_guard.contains_key(&c.id) {
                let mut cycle = cycles_read_guard.get(&c.id).unwrap().lock().await;
                if cycle
                    .assets
                    .get(&c.order.trade_ticker)
                    .is_some_and(|asset| asset.account_id != c.order.account_id)
                {
                    return Ok(());
                }

                cycle.update_on_order_state(
                    c.order_id.clone(),
                    c.status,
                    (&c.order).into(),
                    c.transact_at,
                )?;
                if matches!(
                    c.status,
                    OrderStatus::Rejected
                        | OrderStatus::Failed
                        | OrderStatus::DeniedByBroker
                        | OrderStatus::RejectedByExchange
                ) {
                    warn!(
                        cycle_id = %c.id,
                        order_id = %c.order_id,
                        status = ?c.status,
                        "Order entered an error status"
                    );
                }

                let mut placement_error = None;
                if let Some(lot) = &cycle.active_lot {
                    let assets = &cycle.assets;
                    let placements = lot
                        .legs
                        .iter()
                        .filter(|(_, leg)| leg.status == ExecutingLegStatus::New)
                        .map(|(trade_ticker, leg)| async move {
                            let account_id = &assets[trade_ticker].account_id;
                            let created = Utc::now();
                            let result = self
                                .trade_api_client
                                .place_order(&PlaceOrder {
                                    account_id: account_id.clone(),
                                    trade_ticker: trade_ticker.clone(),
                                    quantity: leg.order_qty,
                                    side: leg.side,
                                    order_type: OrderType::Market,
                                    time_in_force: TimeInForce::Day,
                                    limit_price: None,
                                    stop_price: None,
                                    stop_condition: StopCondition::Unspecified,
                                    legs: Vec::new(),
                                    client_order_id: leg.client_order_id.clone(),
                                    valid_before: ValidBefore::Unspecified,
                                    comment: String::new(),
                                })
                                .await;
                            (trade_ticker.clone(), created, result)
                        });
                    let results = join_all(placements).await;
                    for (trade_ticker, created, result) in results {
                        match result {
                            Ok(response)
                                if !matches!(
                                    response.status,
                                    OrderStatus::Rejected
                                        | OrderStatus::Failed
                                        | OrderStatus::DeniedByBroker
                                        | OrderStatus::RejectedByExchange
                                ) =>
                            {
                                let account_order = AccountOrder::new(
                                    cycle.assets[&trade_ticker].account_id.clone(),
                                    response.order_id.clone(),
                                    trade_ticker.clone(),
                                    created,
                                );
                                cycle.update_on_order_placed(&trade_ticker, response.order_id)?;
                                self.account_order_write_repo.add(&account_order).await?;
                            }
                            result => {
                                match result {
                                    Ok(response) => {
                                        warn!(
                                            cycle_id = %c.id,
                                            %trade_ticker,
                                            status = ?response.status,
                                            description = ?response.status_description,
                                            "Order placement rejected"
                                        );
                                    }
                                    Err(error) => {
                                        warn!(
                                            cycle_id = %c.id,
                                            %trade_ticker,
                                            error = %format_args!("{error:#}"),
                                            "Order placement failed"
                                        );
                                        if matches!(error, TradeAPIError::NotAuthenticated) {
                                            placement_error = Some(Error::from(error));
                                        }
                                    }
                                }
                                cycle.update_on_order_placement_failed(&trade_ticker)?;
                            }
                        }
                    }
                }

                if cycle.is_persistence_needed {
                    self.cycle_write_repo.update(&cycle).await?;
                };

                if matches!(c.status, OrderStatus::Canceled | OrderStatus::Expired) {
                    self.account_order_write_repo
                        .delete(&cycle.assets[&c.order.trade_ticker].account_id, &c.order_id)
                        .await?;
                }

                if cycle.is_event_needed {
                    let now = Utc::now();
                    let event = Event::cycle_updated(&cycle, now);

                    self.event_publisher.publish(event)?;
                };

                if cycle.status == CycleStatus::Failed {
                    warn!(cycle_id = %c.id, "Cycle failed");
                    let mut subscriptions_write_guard = self.subscriptions.write().await;

                    for trade_ticker in cycle.assets.keys() {
                        let mut s = subscriptions_write_guard
                            .get(trade_ticker)
                            .unwrap()
                            .lock()
                            .await;
                        s.delete(c.id);

                        if s.cycle_ids.is_empty() {
                            self.subscription_write_repo.delete(trade_ticker).await?;

                            self.trade_api_client.unsubscribe_order_book(
                                &UnsubscribeOrderBook {
                                    trade_ticker: trade_ticker.clone(),
                                },
                            )?;

                            drop(s);
                            subscriptions_write_guard.remove(trade_ticker);
                        } else {
                            self.subscription_write_repo.add_or_update(&s).await?;
                        };
                    }
                }

                placement_error.map_or(Ok(()), Err)
            } else {
                Err(Error::CycleNotFound)
            }
        }
        .await
        .inspect_err(|error| match error {
            Error::Internal { source } => {
                error!(
                    error = %format_args!("{source:#}"),
                    "update_on_order_state failed"
                );
            }
            _ => warn!(cycle_id = %c.id, ?error, "update_on_order_state rejected"),
        })
    }

    async fn update_assets(&self) -> Result<(), Error> {
        let mut assets: HashMap<(String, String), Vec<Uuid>> = HashMap::new();
        {
            let cycles = self.cycles.read().await;
            for (id, cycle) in cycles.iter() {
                let cycle = cycle.lock().await;
                if cycle.status == CycleStatus::Finished {
                    continue;
                }
                for asset in cycle.assets.values() {
                    assets
                        .entry((asset.account_id.clone(), asset.trade_ticker.clone()))
                        .or_default()
                        .push(*id);
                }
            }
        }

        for ((account_id, trade_ticker), cycle_ids) in assets {
            let _ = async {
                let params = self
                    .trade_api_client
                    .get_asset_params(&GetAssetParams {
                        account_id: account_id.clone(),
                        trade_ticker: trade_ticker.clone(),
                    })
                    .await?;
                let is_active = params.is_tradable == Some(true);
                let mut schedule_intervals = self
                    .trade_api_client
                    .get_asset_schedule(&GetAssetSchedule {
                        trade_ticker: trade_ticker.clone(),
                    })
                    .await?;
                schedule_intervals.retain(|interval| {
                    matches!(
                        interval.r#type.as_str(),
                        "EARLY_TRADING" | "CORE_TRADING" | "LATE_TRADING"
                    )
                });
                for id in cycle_ids {
                    let cycles = self.cycles.read().await;
                    let Some(cycle) = cycles.get(&id) else {
                        continue;
                    };
                    let _ = async {
                        let mut cycle = cycle.lock().await;
                        cycle.update_asset_active_status(&trade_ticker, is_active)?;
                        cycle.update_asset_schedule(
                            &trade_ticker,
                            schedule_intervals.iter().map(Into::into).collect(),
                        )?;
                        if cycle.is_persistence_needed {
                            self.cycle_write_repo.update(&cycle).await?;
                        }
                        if cycle.is_event_needed {
                            self.event_publisher
                                .publish(Event::cycle_updated(&cycle, Utc::now()))?;
                        }
                        Ok(())
                    }
                    .await
                    .inspect_err(|error| match error {
                        Error::Internal { source } => {
                            error!(cycle_id = %id, %account_id, %trade_ticker, error = %format_args!("{source:#}"), "update_assets failed");
                        }
                        _ => warn!(cycle_id = %id, %account_id, %trade_ticker, ?error, "update_assets rejected"),
                    });
                }
                Ok(())
            }
            .await
            .inspect_err(|error| match error {
                Error::Internal { source } => {
                    error!(%account_id, %trade_ticker, error = %format_args!("{source:#}"), "update_assets query failed");
                }
                _ => warn!(%account_id, %trade_ticker, ?error, "update_assets query rejected"),
            });
        }
        Ok(())
    }

    async fn save_setting(&self, c: &SaveSetting) -> Result<(), Error> {
        async {
            let setting = Setting::new(c.key.clone(), c.description.clone());
            self.setting_write_repo.save(&setting).await?;
            Ok(())
        }
        .await
        .inspect_err(|error| {
            if let Error::Internal { source } = error {
                error!(
                    error = %format_args!("{source:#}"),
                    "save_setting failed"
                );
            }
        })
    }

    async fn save_diagnostic_data(&self, c: &SaveDiagnosticData) -> Result<(), Error> {
        if c.url.scheme() != "file" {
            return Err(anyhow!("diagnostic archive URL must use the file scheme").into());
        }
        let destination = c
            .url
            .to_file_path()
            .map_err(|()| anyhow!("invalid path in diagnostic archive URL"))?;
        let log_dir = self
            .log_dir_url
            .to_file_path()
            .map_err(|()| anyhow!("invalid path in log directory URL"))?;
        let snapshot = {
            let cycles = self.cycles.read().await;
            let mut snapshot = Vec::with_capacity(cycles.len());
            for cycle in cycles.values() {
                let cycle = cycle.lock().await;
                snapshot.push(serde_json::to_value(&*cycle).context("failed to capture cycle")?);
            }
            snapshot
        };

        spawn_blocking(move || -> anyhow::Result<()> {
            let log_dir = log_dir
                .canonicalize()
                .context("failed to resolve log directory")?;
            let logs = fs::read_dir(&log_dir).context("failed to read log directory")?;
            let directory = destination
                .parent()
                .filter(|path| !path.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."))
                .canonicalize()
                .context("failed to resolve diagnostic archive directory")?;
            let destination = directory.join(
                destination
                    .file_name()
                    .context("missing diagnostic archive filename")?,
            );
            let staging = tempfile::tempdir_in(&directory)
                .context("failed to create temporary diagnostic archive directory")?;
            let archive_path = staging.path().join("diagnostics.zip");
            let file =
                File::create(&archive_path).context("failed to create diagnostic archive")?;
            let mut archive = ZipWriter::new(file);
            let exported_at = SystemTime::now();
            let file_options =
                SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            const SECONDS_FROM_NTFS_TO_UNIX_EPOCH: u64 = 11_644_473_600;
            let ntfs_epoch = UNIX_EPOCH - Duration::from_secs(SECONDS_FROM_NTFS_TO_UNIX_EPOCH);

            for entry in logs {
                let entry = entry.context("failed to read log directory entry")?;
                let path = entry.path();
                if path == destination
                    || !entry
                        .file_type()
                        .context("failed to read log file type")?
                        .is_file()
                {
                    continue;
                }
                let log = match File::open(&path) {
                    Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                    result => {
                        result.with_context(|| format!("failed to open log {}", path.display()))?
                    }
                };
                let metadata = log.metadata().context("failed to read log metadata")?;
                let log_len = metadata.len();
                let modified = metadata.modified().unwrap_or(exported_at);
                // The DOS timestamp in the ZIP header is stored in local time.
                let local_modified = DateTime::<Local>::from(modified).naive_local();
                let options = file_options
                    .last_modified_time(ZipDateTime::try_from(local_modified).unwrap_or_default());
                let times = [
                    Some(modified),
                    metadata.accessed().ok(),
                    metadata.created().ok(),
                ];
                let ntfs_times = times.map(|time| {
                    let elapsed = time?.duration_since(ntfs_epoch).ok()?;
                    let ticks = u64::try_from(elapsed.as_nanos() / 100).ok()?;
                    (ticks != 0).then_some(ticks)
                });
                // The NTFS field requires all three timestamps. The extended field allows gaps.
                let options = match ntfs_times {
                    [Some(modified), Some(accessed), Some(created)] => {
                        options.with_ntfs_times(modified, accessed, created)
                    }
                    _ => {
                        let [modified, accessed, created] = times.map(|time| {
                            let elapsed = time?.duration_since(UNIX_EPOCH).ok()?;
                            u32::try_from(elapsed.as_secs()).ok()
                        });
                        options.with_extended_timestamp(modified, accessed, created)
                    }
                }
                .with_context(|| {
                    format!("failed to encode timestamps for log {}", path.display())
                })?;
                archive
                    .start_file_from_path(
                        Path::new("logs").join(entry.file_name()),
                        options.large_file(log_len > u32::MAX.into()),
                    )
                    .context("failed to add log to diagnostic archive")?;
                io::copy(&mut log.take(log_len), &mut archive)
                    .with_context(|| format!("failed to archive log {}", path.display()))?;
            }

            let snapshot_time = DateTime::<Local>::from(exported_at);
            let snapshot_options = file_options
                .last_modified_time(
                    ZipDateTime::try_from(snapshot_time.naive_local()).unwrap_or_default(),
                )
                .with_extended_timestamp(u32::try_from(snapshot_time.timestamp()).ok(), None, None)
                .context("failed to encode cycle snapshot timestamp")?;
            archive
                .start_file("cycles.json", snapshot_options)
                .context("failed to add cycle snapshot to diagnostic archive")?;
            serde_json::to_writer_pretty(&mut archive, &snapshot)
                .context("failed to archive cycle snapshot")?;
            archive
                .finish()
                .context("failed to finish diagnostic archive")?;
            fs::rename(&archive_path, &destination).with_context(|| {
                format!(
                    "failed to save diagnostic archive to {}",
                    destination.display()
                )
            })?;
            Ok(())
        })
        .await
        .context("save_diagnostic_data task failed")??;

        Ok(())
    }

    async fn api_key_exists(&self, q: &APIKeyExists) -> Result<bool, Error> {
        async {
            let exists = self.api_key_read_repo.api_key_exists(q.key_type).await?;
            Ok(exists)
        }
        .await
        .inspect_err(|error| {
            if let Error::Internal { source } = error {
                error!(
                    error = %format_args!("{source:#}"),
                    "api_key_exists failed"
                );
            }
        })
    }

    async fn get_subscription(&self, q: &GetSubscription) -> HashSet<Uuid> {
        match self.subscriptions.read().await.get(&q.trade_ticker) {
            Some(subscription) => subscription.lock().await.cycle_ids.clone(),
            _ => HashSet::new(),
        }
    }

    async fn get_accounts(&self) -> Result<Vec<ResultAccount>, Error> {
        let accounts = self.trade_api_client.get_accounts().await?;
        Ok(accounts
            .into_iter()
            .map(|account| ResultAccount {
                account_id: account.account_id,
                r#type: account.r#type,
                equity: account.equity,
            })
            .collect())
    }

    async fn get_cycles(&self) -> Result<Vec<ResultCycle>, Error> {
        let cycles = self.cycles.read().await;
        let mut result = Vec::with_capacity(cycles.len());
        for cycle in cycles.values() {
            let cycle = cycle.lock().await;
            result.push((&*cycle).into());
        }
        Ok(result)
    }

    async fn get_cycle(&self, q: &GetCycle) -> Result<Option<ResultCycle>, Error> {
        let cycles = self.cycles.read().await;
        let Some(cycle) = cycles.get(&q.id) else {
            return Ok(None);
        };
        let cycle = cycle.lock().await;

        Ok(Some((&*cycle).into()))
    }

    async fn get_trades(&self, q: &GetTrades) -> Result<Vec<ResultTrade>, Error> {
        async {
            let trades = self
                .trade_read_repo
                .get_trades(q.cycle_id, q.synthetic_order_id)
                .await?;

            Ok(trades.iter().map(Into::into).collect())
        }
        .await
        .inspect_err(|error| {
            if let Error::Internal { source } = error {
                error!(
                    error = %format_args!("{source:#}"),
                    "get_trades failed"
                );
            }
        })
    }

    async fn get_setting(&self, q: &GetSetting) -> Result<Option<ResultSetting>, Error> {
        async {
            let setting = self.setting_read_repo.get_setting(&q.key).await?;

            Ok(setting.map(Into::into))
        }
        .await
        .inspect_err(|error| {
            if let Error::Internal { source } = error {
                error!(
                    error = %format_args!("{source:#}"),
                    "get_setting failed"
                );
            }
        })
    }
}

impl ServiceImpl {
    pub async fn new(
        api_key_write_repo: Arc<dyn APIKeyWriteRepository>,
        api_key_read_repo: Arc<dyn APIKeyReadRepository>,
        account_order_write_repo: Arc<dyn AccountOrderWriteRepository>,
        cycle_write_repo: Arc<dyn CycleWriteRepository>,
        cycle_read_repo: Arc<dyn CycleReadRepository>,
        subscription_write_repo: Arc<dyn SubscriptionWriteRepository>,
        subscription_read_repo: Arc<dyn SubscriptionReadRepository>,
        trade_write_repo: Arc<dyn TradeWriteRepository>,
        trade_read_repo: Arc<dyn TradeReadRepository>,
        setting_write_repo: Arc<dyn SettingWriteRepository>,
        setting_read_repo: Arc<dyn SettingReadRepository>,
        trade_api_client: Arc<dyn TradeAPIClient>,
        si_service_inner_client: Arc<dyn SIServiceInnerClient>,
        event_publisher: Arc<dyn EventPublisher>,
        log_dir_url: &Url,
    ) -> anyhow::Result<Self> {
        let cycles = cycle_read_repo
            .get_cycles()
            .await
            .context("failed to load cycles during service initialization")?;

        let cycles_rwl = RwLock::new(HashMap::new());
        {
            let mut write_guard = cycles_rwl.write().await;
            for mut cycle in cycles {
                // Order books are restored by the live subscriptions.
                for group in cycle.groups.values_mut() {
                    if group.opening_filled_qty
                        != group.take_profit_filled_qty + group.stop_loss_filled_qty
                    {
                        group.open_pnl = None;
                    }
                }
                if cycle.groups.values().any(|group| group.open_pnl.is_none()) {
                    cycle.open_pnl = None;
                }
                write_guard.insert(cycle.id, Mutex::new(cycle));
            }
        };

        let subscriptions = subscription_read_repo
            .get_all()
            .await
            .context("failed to load subscriptions during service initialization")?;
        let subscriptions_rwl = RwLock::new(HashMap::new());
        {
            let mut write_guard = subscriptions_rwl.write().await;
            for s in subscriptions {
                if !s.cycle_ids.is_empty() {
                    trade_api_client
                        .subscribe_order_book(&SubscribeOrderBook {
                            trade_ticker: s.trade_ticker.clone(),
                        })
                        .context("failed to restore order book subscription")?;
                }
                write_guard.insert(s.trade_ticker.clone(), Mutex::new(s));
            }
        };

        Ok(Self {
            account_order_write_repo,
            api_key_read_repo,
            api_key_write_repo,
            cycles: cycles_rwl,
            subscriptions: subscriptions_rwl,
            cycle_write_repo,
            subscription_write_repo,
            //as_read_repo,
            trade_write_repo,
            trade_read_repo,
            setting_write_repo,
            setting_read_repo,
            trade_api_client,
            si_service_inner_client,
            event_publisher,
            log_dir_url: log_dir_url.clone(),
        })
    }
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;

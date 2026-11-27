use std::{sync::Arc, time::Duration};

use anyhow::{Context, Result};
use backon::BackoffBuilder;
use chrono::{DateTime, Utc};
use tokio::{
    sync::mpsc,
    task::JoinSet,
    time::{Instant, sleep, timeout},
};
use tonic::{Code, Status, transport::Channel};
use tracing::warn;

use super::{
    trade_api_impl::{
        Authorization, MAX_RETRY_DELAY, RPC_TIMEOUT, TradeAPIImpl, authorized_request, retry_policy,
    },
    trade_api_mapping as mapping,
};
use crate::core::{
    application::ports::tradeapi::schema::errors::Error as TradeAPIError,
    ports::{
        account_order_read_repository::AccountOrderReadRepository,
        tradeapi::schema::events::TradingEvent,
    },
};
use crate::infrastructure::tradeapi::proto::grpc::tradeapi::v1::{accounts, orders};

use crate::core::domain::aggregates::account_order::AccountOrder;

impl TradeAPIImpl {
    pub async fn run_trading_stream(&self) -> Result<()> {
        let mut tokens = self.jwt.subscribe();
        let mut streams = JoinSet::new();
        'sessions: loop {
            let session = tokens.borrow_and_update().clone();
            if let Some(session) = session {
                let mut backoff = retry_policy().build();
                let accounts = loop {
                    let result = tokio::select! {
                        biased;
                        result = tokens.changed() => {
                            result.context("Trade API authentication channel closed")?;
                            continue 'sessions;
                        }
                        result = self.fetch_accounts(&session.authorization) => result,
                    };
                    match result {
                        Ok(accounts) => break accounts,
                        Err(TradeAPIError::NotAuthenticated) => {
                            tokens
                                .changed()
                                .await
                                .context("Trade API authentication channel closed")?;
                            continue 'sessions;
                        }
                        Err(error) => {
                            warn!(error = %format_args!("{error:#}"), "Trade API account discovery failed")
                        }
                    }
                    tokio::select! {
                        biased;
                        result = tokens.changed() => {
                            result.context("Trade API authentication channel closed")?;
                            continue 'sessions;
                        }
                        _ = sleep(backoff.next().unwrap_or(MAX_RETRY_DELAY)) => {}
                    }
                };
                for account in accounts {
                    streams.spawn(Self::trading_worker(
                        self.channel.clone(),
                        account.account_id,
                        session.authorization.clone(),
                        self.trading_sender.clone(),
                        self.account_order_read_repo.clone(),
                    ));
                }
            }
            tokio::select! {
                biased;
                result = tokens.changed() => {
                    result.context("Trade API authentication channel closed")?;
                    streams.shutdown().await;
                }
                Some(result) = streams.join_next(), if !streams.is_empty() => {
                    result.context("Trade API trading task stopped")?;
                    anyhow::bail!("Trade API trading task stopped");
                }
            }
        }
    }

    async fn trading_worker(
        channel: Channel,
        account_id: String,
        authorization: Authorization,
        sender: mpsc::Sender<TradingEvent>,
        repo: Arc<dyn AccountOrderReadRepository>,
    ) {
        let mut backoff = retry_policy().build();
        loop {
            let started = Instant::now();
            let error = Self::read_trading(
                channel.clone(),
                &account_id,
                authorization.clone(),
                &sender,
                repo.as_ref(),
            )
            .await
            .unwrap_err();
            warn!(%account_id, %error, "Trade API trading streams interrupted");
            if error.code() == Code::Unauthenticated {
                std::future::pending::<()>().await;
            }
            if started.elapsed() >= Duration::from_secs(30) {
                backoff = retry_policy().build();
            }
            sleep(backoff.next().unwrap_or(MAX_RETRY_DELAY)).await;
        }
    }

    async fn read_trading(
        channel: Channel,
        account_id: &str,
        authorization: Authorization,
        sender: &mpsc::Sender<TradingEvent>,
        repo: &dyn AccountOrderReadRepository,
    ) -> Result<(), Status> {
        let local = repo.get_orders(account_id).await.map_err(|error| {
            let mut status = Status::internal(format!("{error:#}"));
            status.set_source(Arc::from(error.into_boxed_dyn_error()));
            status
        })?;
        let mut orders_client =
            orders::orders_service_client::OrdersServiceClient::new(channel.clone());
        let mut trades_client = orders_client.clone();
        let mut account_client =
            accounts::accounts_service_client::AccountsServiceClient::new(channel.clone());
        // All subscriptions must be established before requesting history.
        let (orders, trades, account) = timeout(RPC_TIMEOUT, async {
            tokio::try_join!(
                orders_client.subscribe_orders(authorized_request(
                    orders::SubscribeOrdersRequest {
                        account_id: account_id.into()
                    },
                    authorization.clone()
                )),
                trades_client.subscribe_trades(authorized_request(
                    orders::SubscribeTradesRequest {
                        account_id: account_id.into()
                    },
                    authorization.clone()
                )),
                account_client.subscribe_account(authorized_request(
                    accounts::GetAccountRequest {
                        account_id: account_id.into()
                    },
                    authorization.clone()
                )),
            )
        })
        .await
        .map_err(|_| Status::deadline_exceeded("Trading subscriptions timeout"))??;
        let mut orders = orders.into_inner();
        let mut trades = trades.into_inner();
        let mut account = account.into_inner();
        let recovery = recover(channel, account_id, authorization, &local, sender);
        tokio::pin!(recovery);
        let mut buffered = Vec::new();
        let states = loop {
            tokio::select! {
                result = &mut recovery => break result?,
                response = trades.message() => buffered.push(
                    mapping::trades_updated(stream_message(response)?, account_id)
                        .map_err(|error| {
                            let mut status = Status::data_loss(format!("{error:#}"));
                            status.set_source(Arc::from(error.into_boxed_dyn_error()));
                            status
                        })?
                ),
                response = orders.message() => buffered.push(
                    mapping::orders_updated(stream_message(response)?, account_id)
                        .map_err(|error| {
                            let mut status = Status::data_loss(format!("{error:#}"));
                            status.set_source(Arc::from(error.into_boxed_dyn_error()));
                            status
                        })?
                ),
                response = account.message() => buffered.push(
                    mapping::account_updated(stream_message(response)?, account_id)
                        .map_err(|error| {
                            let mut status = Status::data_loss(format!("{error:#}"));
                            status.set_source(Arc::from(error.into_boxed_dyn_error()));
                            status
                        })?
                ),
            }
            if buffered.len() >= 10_000 {
                return Err(Status::resource_exhausted("Trading recovery buffer full"));
            }
        };
        // History and buffered executions precede every cancellation. Cycle owns deduplication.
        let mut other = Vec::new();
        for event in buffered {
            if matches!(event, TradingEvent::TradesUpdated(_)) {
                send(sender, event).await?;
            } else {
                other.push(event);
            }
        }
        if let Some(states) = states {
            send(sender, states).await?;
        }
        for event in other {
            send(sender, event).await?;
        }
        loop {
            let event = tokio::select! {
                response = trades.message() => mapping::trades_updated(stream_message(response)?, account_id),
                response = orders.message() => mapping::orders_updated(stream_message(response)?, account_id),
                response = account.message() => mapping::account_updated(stream_message(response)?, account_id),
            }.map_err(|error| {
                let mut status = Status::data_loss(format!("{error:#}"));
                status.set_source(Arc::from(error.into_boxed_dyn_error()));
                status
            })?;
            send(sender, event).await?;
        }
    }
}

fn stream_message<T>(response: Result<Option<T>, Status>) -> Result<T, Status> {
    response?.ok_or_else(|| Status::unavailable("Trading stream closed"))
}

async fn send(sender: &mpsc::Sender<TradingEvent>, event: TradingEvent) -> Result<(), Status> {
    sender
        .send(event)
        .await
        .map_err(|_| Status::cancelled("Trading event receiver closed"))
}

async fn recover(
    channel: Channel,
    account_id: &str,
    authorization: Authorization,
    local: &[AccountOrder],
    sender: &mpsc::Sender<TradingEvent>,
) -> Result<Option<TradingEvent>, Status> {
    if local.is_empty() {
        return Ok(None);
    }
    let start = local.iter().map(|order| order.created).min().unwrap();
    let mut client = accounts::accounts_service_client::AccountsServiceClient::new(channel.clone());
    let mut intervals = vec![(start, Utc::now())];
    let mut history = Vec::new();
    // Trades has a limit but no cursor. Split saturated intervals rather than
    // treating a truncated history as complete and canceling an executed order.
    const LIMIT: i32 = 1_000;
    while let Some((start, end)) = intervals.pop() {
        let request = accounts::TradesRequest {
            account_id: account_id.into(),
            limit: LIMIT,
            interval: Some(super::proto::google::r#type::Interval {
                start_time: Some(proto_timestamp(start)),
                end_time: Some(proto_timestamp(end)),
            }),
        };
        let response = timeout(
            RPC_TIMEOUT,
            client.trades(authorized_request(request, authorization.clone())),
        )
        .await
        .map_err(|_| Status::deadline_exceeded("Trades history timeout"))??
        .into_inner();
        if response.trades.len() >= LIMIT as usize {
            let middle = start + (end - start) / 2;
            if middle == start || middle == end {
                return Err(Status::resource_exhausted(
                    "Trades history interval is saturated",
                ));
            }
            intervals.push((middle, end));
            intervals.push((start, middle));
        } else {
            history.extend(
                response
                    .trades
                    .into_iter()
                    .filter(|trade| local.iter().any(|order| order.order_id == trade.order_id)),
            );
        }
    }
    history.sort_by_key(|trade| {
        trade
            .timestamp
            .as_ref()
            .map(|time| (time.seconds, time.nanos))
    });
    let history = mapping::trades_updated(
        orders::SubscribeTradesResponse { trades: history },
        account_id,
    )
    .map_err(|error| {
        let mut status = Status::data_loss(format!("{error:#}"));
        status.set_source(Arc::from(error.into_boxed_dyn_error()));
        status
    })?;
    send(sender, history).await?;
    let mut client = orders::orders_service_client::OrdersServiceClient::new(channel);
    let response = timeout(
        RPC_TIMEOUT,
        client.get_orders(authorized_request(
            orders::OrdersRequest {
                account_id: account_id.into(),
            },
            authorization.clone(),
        )),
    )
    .await
    .map_err(|_| Status::deadline_exceeded("GetOrders timeout"))??
    .into_inner();
    let mut states = response.orders;
    // GetOrders may omit terminal orders. Resolve them individually instead of
    // assuming that an absent order was canceled.
    for snapshot in local {
        if states
            .iter()
            .any(|state| state.order_id == snapshot.order_id)
        {
            continue;
        }
        let response = timeout(
            RPC_TIMEOUT,
            client.get_order(authorized_request(
                orders::GetOrderRequest {
                    account_id: account_id.into(),
                    order_id: snapshot.order_id.clone(),
                },
                authorization.clone(),
            )),
        )
        .await
        .map_err(|_| Status::deadline_exceeded("GetOrder timeout"))?;
        let state = match response {
            Ok(response) => response.into_inner(),
            Err(error) if error.code() == Code::NotFound => orders::OrderState {
                order_id: snapshot.order_id.clone(),
                status: orders::OrderStatus::Failed as i32,
                status_description: Some(format!("Trade API GetOrder failed: {error}")),
                ..Default::default()
            },
            Err(error) => return Err(error),
        };
        if state.order_id != snapshot.order_id {
            return Err(Status::data_loss("Unexpected GetOrder order ID"));
        }
        states.push(state);
    }
    for state in &mut states {
        if let Some(snapshot) = local.iter().find(|order| order.order_id == state.order_id) {
            *state = restore_order_fields(std::mem::take(state), snapshot);
        }
    }
    let states = mapping::orders_updated(
        orders::SubscribeOrdersResponse { orders: states },
        account_id,
    )
    .map_err(|error| {
        let mut status = Status::data_loss(format!("{error:#}"));
        status.set_source(Arc::from(error.into_boxed_dyn_error()));
        status
    })?;
    Ok(Some(states))
}

fn restore_order_fields(
    mut state: orders::OrderState,
    snapshot: &AccountOrder,
) -> orders::OrderState {
    state.order.get_or_insert_with(|| orders::Order {
        account_id: snapshot.account_id.clone(),
        symbol: snapshot.trade_ticker.clone(),
        quantity: Some(super::proto::google::r#type::Decimal { value: "0".into() }),
        ..Default::default()
    });
    state
        .transact_at
        .get_or_insert_with(|| proto_timestamp(snapshot.created));
    state
        .accept_at
        .get_or_insert_with(|| proto_timestamp(snapshot.created));
    state
}

fn proto_timestamp(value: DateTime<Utc>) -> prost_types::Timestamp {
    prost_types::Timestamp {
        seconds: value.timestamp(),
        nanos: value.timestamp_subsec_nanos() as i32,
    }
}

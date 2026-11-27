use super::mapping::OrderBookState;
use super::*;
use crate::core::ports::tradeapi::schema::events::{
    OrderBookUpdated, OrdersUpdated, TradesUpdated,
};
use crate::core::ports::tradeapi::trading_events_handler::TradingEventsHandler;
use crate::{
    core::domain::aggregates::account_order::AccountOrder,
    shared::common::{
        OrderStatus, OrderType, Side as TradingSide, StopCondition, TimeInForce, ValidBefore,
    },
};
use async_trait::async_trait;
use tokio::{
    net::TcpListener,
    sync::{RwLock, oneshot},
    task::JoinSet,
};
use tokio_stream::wrappers::{ReceiverStream, TcpListenerStream};
use tonic::{
    Response, Status,
    transport::{Server, server::Router},
};

use crate::infrastructure::tradeapi::proto::{
    google::r#type::Decimal as ProtoDecimal,
    grpc::tradeapi::v1::{
        self as proto,
        accounts::{
            self,
            accounts_service_server::{AccountsService, AccountsServiceServer},
        },
        assets::{
            self,
            assets_service_server::{AssetsService, AssetsServiceServer},
        },
        auth::{
            AuthResponse, SubscribeJwtRenewalResponse, TokenDetailsResponse,
            auth_service_server::{AuthService, AuthServiceServer},
        },
        marketdata::{
            StreamOrderBook, SubscribeOrderBookRequest, SubscribeOrderBookResponse,
            market_data_service_server::{MarketDataService, MarketDataServiceServer},
            stream_order_book::{
                Row,
                row::{Action, Side},
            },
        },
        orders::{
            self,
            orders_service_server::{OrdersService, OrdersServiceServer},
        },
    },
};

const TEST_TIMEOUT: Duration = Duration::from_secs(5);

// Protocol mapping

#[test]
fn malformed_equity_is_omitted_from_the_account() {
    let account = Account::from(accounts::GetAccountResponse {
        account_id: "A".into(),
        equity: Some(ProtoDecimal {
            value: "invalid".into(),
        }),
        ..Default::default()
    });

    assert_eq!(account.account_id, "A");
    assert_eq!(account.equity, None);
}

#[test]
fn converts_finam_rows_to_price_level_updates_with_a_snapshot_marker() {
    let trade_ticker = "SBER@MISX";
    let mut state = OrderBookState::new(trade_ticker);
    let mut update = StreamOrderBook {
        symbol: trade_ticker.into(),
        rows: vec![row("100", "3", true, Action::Add, "B")],
        is_data_snapshot: false,
    };
    assert!(state.apply(update.clone()).unwrap().is_none());
    let first = state
        .apply(snapshot(trade_ticker, "100", "101").order_book.remove(0))
        .unwrap()
        .unwrap();
    assert!(first.is_snapshot);
    let delta = state.apply(update.clone()).unwrap().unwrap();
    assert!(!delta.is_snapshot);
    assert_eq!(delta.bids[0].quantity, Decimal::from(13));
    assert!(delta.asks.is_empty());

    update.rows = vec![row("100.0", "0", true, Action::Remove, "")];
    let delta = state.apply(update.clone()).unwrap().unwrap();
    assert_eq!(delta.bids[0].quantity, Decimal::from(3));
    update.rows = vec![row("100", "0", true, Action::Remove, "B")];
    let delta = state.apply(update).unwrap().unwrap();
    assert!(!delta.is_snapshot);
    assert_eq!(delta.bids[0].quantity, Decimal::ZERO);
    assert_eq!(first.asks[0].price, Decimal::from(101));
}

#[test]
fn unary_order_result_preserves_state_without_decoding_embedded_orders() {
    let result = OrderState::try_from(orders::OrderState {
        order_id: "order-123".into(),
        exec_id: "exec-456".into(),
        status: orders::OrderStatus::PartiallyFilled as i32,
        remaining_quantity: Some(ProtoDecimal {
            value: "7.5".into(),
        }),
        status_description: Some("Partially filled".into()),
        order: Some(orders::Order {
            quantity: Some(ProtoDecimal {
                value: "invalid".into(),
            }),
            ..Default::default()
        }),
        sltp_order: Some(orders::SltpOrder {
            side: -1,
            ..Default::default()
        }),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(result.order_id, "order-123");
    assert_eq!(result.exec_id, "exec-456");
    assert_eq!(result.status, OrderStatus::PartiallyFilled);
    assert_eq!(result.remaining_quantity, Some(Decimal::new(75, 1)));
    assert_eq!(
        result.status_description.as_deref(),
        Some("Partially filled")
    );
    let value = serde_json::to_value(result).unwrap();
    assert!(value.get("order").is_none());
    assert!(value.get("sltp_order").is_none());
}

#[test]
fn enum_mapping_preserves_finam_status_codes_and_rejects_unknown_values() {
    assert_eq!(OrderStatus::try_from(9).unwrap(), OrderStatus::Rejected);
    assert_eq!(orders::OrderStatus::from(OrderStatus::Rejected) as i32, 9);
    assert_eq!(OrderStatus::try_from(27).unwrap(), OrderStatus::SlGuardTime);
    assert_eq!(
        orders::OrderStatus::from(OrderStatus::SlGuardTime) as i32,
        27
    );
    assert!(
        OrderStatus::try_from(8)
            .unwrap_err()
            .downcast_ref::<prost::UnknownEnumValue>()
            .is_some()
    );
    assert!(
        TradingSide::try_from(-1)
            .unwrap_err()
            .downcast_ref::<prost::UnknownEnumValue>()
            .is_some()
    );
    assert_eq!(proto::Side::from(TradingSide::Buy), proto::Side::Buy);
    assert_eq!(
        orders::TimeInForce::from(TimeInForce::Fok),
        orders::TimeInForce::Fok
    );
}

// Authentication and live streams

#[tokio::test]
async fn authenticates_renews_reconnects_and_cancels_order_book_streams() {
    let (renewals, mut renewal_calls) = mpsc::unbounded_channel();
    let (books, mut book_calls) = mpsc::unbounded_channel();
    let server = FinamServer {
        renewals,
        books,
        token_failures: Default::default(),
        trading: None,
    };
    let mut tasks = JoinSet::new();
    let endpoint = start_server(
        Server::builder()
            .add_service(AuthServiceServer::new(server.clone()))
            .add_service(AccountsServiceServer::new(server.clone()))
            .add_service(MarketDataServiceServer::new(server)),
        &mut tasks,
    )
    .await;
    let repo = Arc::new(TestAPIKeyInnerReadRepo::default());
    let client = test_client(endpoint, repo.clone(), TestAccountOrderReadRepo::default());
    let command = SubscribeOrderBook {
        trade_ticker: "SBER@MISX".into(),
    };
    client.subscribe_order_book(&command).unwrap();
    let auth_client = client.clone();
    tasks.spawn(async move { auth_client.run_authentication().await.unwrap() });
    let market_client = client.clone();
    tasks.spawn(async move { market_client.run_market_data_stream().await.unwrap() });

    *repo.0.write().await = Some("first-key".into());
    client.refresh_authentication();
    let first = next_call(&mut book_calls).await;
    assert_eq!(first.trade_ticker, command.trade_ticker);
    assert_eq!(first.authorization, "Bearer first-key-jwt");
    first
        .sender
        .send(Ok(snapshot(&command.trade_ticker, "100", "101")))
        .await
        .unwrap();
    let event = next_nonempty_event(client.as_ref()).await;
    assert_eq!(event.trade_ticker, command.trade_ticker);
    assert_eq!(event.bids[0].price, Decimal::from(100));
    assert!(event.is_snapshot);

    let renewal = next_call(&mut renewal_calls).await;
    renewal
        .send(Ok(SubscribeJwtRenewalResponse {
            token: "renewed-jwt".into(),
        }))
        .await
        .unwrap();
    let second = next_call(&mut book_calls).await;
    assert_eq!(second.authorization, "Bearer renewed-jwt");
    timeout(TEST_TIMEOUT, first.sender.closed()).await.unwrap();
    second
        .sender
        .send(Ok(snapshot(&command.trade_ticker, "102", "103")))
        .await
        .unwrap();
    assert_eq!(
        next_nonempty_event(client.as_ref()).await.bids[0].price,
        Decimal::from(102)
    );

    second
        .sender
        .send(Err(Status::unavailable("Test disconnect")))
        .await
        .unwrap();
    let third = next_call(&mut book_calls).await;
    assert_eq!(third.authorization, "Bearer renewed-jwt");
    third
        .sender
        .send(Ok(snapshot(&command.trade_ticker, "104", "105")))
        .await
        .unwrap();
    assert_eq!(
        next_nonempty_event(client.as_ref()).await.bids[0].price,
        Decimal::from(104)
    );
    client
        .unsubscribe_order_book(&UnsubscribeOrderBook {
            trade_ticker: command.trade_ticker.clone(),
        })
        .unwrap();
    timeout(TEST_TIMEOUT, third.sender.closed()).await.unwrap();

    client.subscribe_order_book(&command).unwrap();
    let fourth = next_call(&mut book_calls).await;
    *repo.0.write().await = None;
    client.refresh_authentication();
    timeout(TEST_TIMEOUT, fourth.sender.closed()).await.unwrap();
    client
        .unsubscribe_order_book(&UnsubscribeOrderBook {
            trade_ticker: command.trade_ticker.clone(),
        })
        .unwrap();
    *repo.0.write().await = Some("replacement-key".into());
    client.refresh_authentication();
    assert!(
        timeout(Duration::from_millis(200), book_calls.recv())
            .await
            .is_err()
    );
    client.subscribe_order_book(&command).unwrap();
    let fifth = next_call(&mut book_calls).await;
    assert_eq!(fifth.authorization, "Bearer replacement-key-jwt");
    assert_eq!(fifth.trade_ticker, command.trade_ticker);

    tasks.shutdown().await;
}

#[tokio::test]
async fn trading_streams_and_unary_orders_share_authentication_with_market_data() {
    let (renewals, mut renewal_calls) = mpsc::unbounded_channel();
    let (books, mut book_calls) = mpsc::unbounded_channel();
    let (orders, mut order_calls) = mpsc::unbounded_channel();
    let (trades, mut trade_calls) = mpsc::unbounded_channel();
    let (accounts, mut account_calls) = mpsc::unbounded_channel();
    let (unary, mut unary_calls) = mpsc::unbounded_channel();
    let server = FinamServer {
        renewals,
        books,
        token_failures: Default::default(),
        trading: Some(TradingCalls {
            recovery: None,
            orders,
            trades,
            accounts,
            unary,
        }),
    };
    let token_failures = server.token_failures.clone();
    let mut tasks = JoinSet::new();
    let endpoint = start_server(
        Server::builder()
            .add_service(AuthServiceServer::new(server.clone()))
            .add_service(MarketDataServiceServer::new(server.clone()))
            .add_service(OrdersServiceServer::new(server.clone()))
            .add_service(AssetsServiceServer::new(server.clone()))
            .add_service(AccountsServiceServer::new(server)),
        &mut tasks,
    )
    .await;
    let repo = Arc::new(TestAPIKeyInnerReadRepo::default());
    let client = test_client(endpoint, repo.clone(), TestAccountOrderReadRepo::default());
    assert!(matches!(
        client.place_order(&place_command()).await,
        Err(TradeAPIError::NotAuthenticated)
    ));
    assert!(matches!(
        client
            .cancel_order(&CancelOrder {
                account_id: "A".into(),
                order_id: "order".into()
            })
            .await,
        Err(TradeAPIError::NotAuthenticated)
    ));
    assert!(matches!(
        client.get_accounts().await,
        Err(TradeAPIError::NotAuthenticated)
    ));
    assert!(matches!(
        client
            .get_asset_params(&GetAssetParams {
                account_id: "A".into(),
                trade_ticker: "A@X".into()
            })
            .await,
        Err(TradeAPIError::NotAuthenticated)
    ));
    assert!(matches!(
        client
            .get_asset_schedule(&GetAssetSchedule {
                trade_ticker: "A@X".into()
            })
            .await,
        Err(TradeAPIError::NotAuthenticated)
    ));
    assert!(unary_calls.try_recv().is_err());
    let auth_client = client.clone();
    tasks.spawn(async move { auth_client.run_authentication().await.unwrap() });
    let market_client = client.clone();
    tasks.spawn(async move { market_client.run_market_data_stream().await.unwrap() });
    let trading_client = client.clone();
    tasks.spawn(async move { trading_client.run_trading_stream().await.unwrap() });
    client
        .subscribe_order_book(&SubscribeOrderBook {
            trade_ticker: "SBER@MISX".into(),
        })
        .unwrap();
    *repo.0.write().await = Some("first-key".into());
    client.refresh_authentication();
    let first_book = next_call(&mut book_calls).await;
    let mut first_orders = Vec::new();
    let mut first_trades = Vec::new();
    let mut first_accounts = Vec::new();
    for _ in 0..2 {
        first_orders.push(next_call(&mut order_calls).await);
        first_trades.push(next_call(&mut trade_calls).await);
        first_accounts.push(next_call(&mut account_calls).await);
    }
    first_orders.sort_by(|a, b| a.account_id.cmp(&b.account_id));
    first_trades.sort_by(|a, b| a.account_id.cmp(&b.account_id));
    first_accounts.sort_by(|a, b| a.account_id.cmp(&b.account_id));
    let accounts = client.get_accounts().await.unwrap();
    assert_eq!(accounts.len(), 2);
    assert_eq!(accounts[0].account_id, "A");
    assert_eq!(accounts[0].r#type, "FORTS");
    assert_eq!(accounts[0].equity, Some(Decimal::new(9439914, 2)));
    assert_eq!(accounts[1].account_id, "B");
    assert_eq!(accounts[1].r#type, "MC");
    assert_eq!(accounts[1].equity, None);
    assert_eq!(
        client
            .get_asset_params(&GetAssetParams {
                account_id: "A".into(),
                trade_ticker: "SBER@MISX".into(),
            })
            .await
            .unwrap()
            .is_tradable,
        Some(true)
    );
    assert!(
        client
            .get_asset_schedule(&GetAssetSchedule {
                trade_ticker: "SBER@MISX".into(),
            })
            .await
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        client
            .get_asset_params(&GetAssetParams {
                account_id: "A".into(),
                trade_ticker: "unauthenticated".into(),
            })
            .await,
        Err(TradeAPIError::NotAuthenticated)
    ));
    assert!(matches!(
        client
            .get_asset_schedule(&GetAssetSchedule {
                trade_ticker: "unauthenticated".into(),
            })
            .await,
        Err(TradeAPIError::NotAuthenticated)
    ));
    token_failures
        .write()
        .await
        .insert("first-key-jwt".into(), tonic::Code::Unauthenticated);
    assert!(matches!(
        client.get_accounts().await,
        Err(TradeAPIError::NotAuthenticated)
    ));
    token_failures.write().await.clear();
    assert_eq!(
        client.jwt.borrow().as_ref().unwrap().authorization,
        "Bearer first-key-jwt"
    );
    assert_eq!(
        first_orders
            .iter()
            .map(|c| c.account_id.as_str())
            .collect::<Vec<_>>(),
        ["A", "B"]
    );
    for index in 0..2 {
        assert_eq!(first_orders[index].authorization, "Bearer first-key-jwt");
        assert_eq!(first_trades[index].authorization, "Bearer first-key-jwt");
        assert_eq!(first_accounts[index].authorization, "Bearer first-key-jwt");
        assert_eq!(
            first_trades[index].account_id,
            first_orders[index].account_id
        );
        assert_eq!(
            first_accounts[index].account_id,
            first_orders[index].account_id
        );
    }

    let command = place_command();
    let placed = client.place_order(&command).await.unwrap();
    assert_eq!(placed.order_id, "order-123");
    assert_eq!(placed.exec_id, "exec-456");
    assert_eq!(placed.status, OrderStatus::New);
    assert_eq!(placed.remaining_quantity, Some(Decimal::from(10)));
    assert_eq!(placed.status_description.as_deref(), Some("Accepted"));
    assert_eq!(
        next_call(&mut unary_calls).await,
        (
            command.client_order_id.clone(),
            "Bearer first-key-jwt".into()
        )
    );
    let cancelled = client
        .cancel_order(&CancelOrder {
            account_id: "A".into(),
            order_id: placed.order_id.clone(),
        })
        .await
        .unwrap();
    assert_eq!(cancelled.order_id, placed.order_id);
    assert_eq!(cancelled.status, OrderStatus::Canceled);
    next_call(&mut unary_calls).await;
    let mut failed = command.clone();
    failed.client_order_id = "unavailable".into();
    let TradeAPIError::Internal { source } = client.place_order(&failed).await.unwrap_err() else {
        panic!("expected an internal RPC error");
    };
    assert!(
        source
            .downcast_ref::<Status>()
            .unwrap()
            .message()
            .contains("Ambiguous result")
    );
    next_call(&mut unary_calls).await;
    assert!(unary_calls.try_recv().is_err());

    first_orders[0]
        .sender
        .send(Ok(orders::SubscribeOrdersResponse {
            orders: vec![orders::OrderState {
                order_id: "stream-order".into(),
                status: orders::OrderStatus::Filled as i32,
                order: Some((&command).into()),
                ..Default::default()
            }],
        }))
        .await
        .unwrap();
    match trading_event(&client).await {
        TradingEvent::OrdersUpdated(OrdersUpdated { account_id, orders }) => {
            assert_eq!(account_id, "A");
            assert_eq!(orders[0].order_id, "stream-order");
            assert_eq!(orders[0].status, OrderStatus::Filled);
            let returned_order = orders[0].order.as_ref().unwrap();
            assert_eq!(returned_order.client_order_id, command.client_order_id);
            assert_eq!(returned_order.trade_ticker, command.trade_ticker);
            assert_eq!(returned_order.quantity, command.quantity);
            assert_eq!(returned_order.side, command.side);
            assert_eq!(returned_order.limit_price, command.limit_price);
        }
        event => panic!("Unexpected event: {event:?}"),
    }
    first_trades[0]
        .sender
        .send(Ok(orders::SubscribeTradesResponse {
            trades: vec![proto::AccountTrade {
                account_id: "A".into(),
                trade_id: "trade-1".into(),
                price: Some(ProtoDecimal {
                    value: "150.50".into(),
                }),
                side: proto::Side::Buy as i32,
                ..Default::default()
            }],
        }))
        .await
        .unwrap();
    match trading_event(&client).await {
        TradingEvent::TradesUpdated(TradesUpdated { account_id, trades }) => {
            assert_eq!(account_id, "A");
            assert_eq!(trades[0].price, command.limit_price);
        }
        event => panic!("Unexpected event: {event:?}"),
    }
    first_accounts[0]
        .sender
        .send(Ok(accounts::GetAccountResponse {
            account_id: "A".into(),
            equity: Some(ProtoDecimal {
                value: "123.45".into(),
            }),
            cash: vec![
                crate::infrastructure::tradeapi::proto::google::r#type::Money {
                    currency_code: "RUB".into(),
                    units: 120,
                    nanos: 500_000_000,
                },
            ],
            ..Default::default()
        }))
        .await
        .unwrap();
    match trading_event(&client).await {
        TradingEvent::AccountUpdated(account) => {
            assert_eq!(account.account_id, "A");
            assert_eq!(account.equity, Some(Decimal::new(12345, 2)));
            assert_eq!(account.cash[0].amount, Decimal::new(1205, 1));
        }
        event => panic!("Unexpected event: {event:?}"),
    }

    // A transient subscription failure reconnects that subscription using the current token.
    first_orders[0]
        .sender
        .send(Err(Status::unavailable("disconnect")))
        .await
        .unwrap();
    let reconnected = next_call(&mut order_calls).await;
    assert_eq!(reconnected.account_id, "A");
    assert_eq!(reconnected.authorization, "Bearer first-key-jwt");
    // Recovery reconnects all subscriptions of this account together.
    assert_eq!(next_call(&mut trade_calls).await.account_id, "A");
    assert_eq!(next_call(&mut account_calls).await.account_id, "A");

    let renewal = next_call(&mut renewal_calls).await;
    renewal
        .send(Ok(SubscribeJwtRenewalResponse {
            token: "renewed-jwt".into(),
        }))
        .await
        .unwrap();
    let renewed_book = next_call(&mut book_calls).await;
    assert_eq!(renewed_book.authorization, "Bearer renewed-jwt");
    timeout(TEST_TIMEOUT, first_book.sender.closed())
        .await
        .unwrap();
    timeout(TEST_TIMEOUT, reconnected.sender.closed())
        .await
        .unwrap();
    let mut renewed_orders = Vec::new();
    let mut renewed_trades = Vec::new();
    let mut renewed_accounts = Vec::new();
    for _ in 0..2 {
        renewed_orders.push(next_call(&mut order_calls).await);
        renewed_trades.push(next_call(&mut trade_calls).await);
        renewed_accounts.push(next_call(&mut account_calls).await);
    }
    for index in 0..2 {
        assert_eq!(renewed_orders[index].authorization, "Bearer renewed-jwt");
        assert_eq!(renewed_trades[index].authorization, "Bearer renewed-jwt");
        assert_eq!(renewed_accounts[index].authorization, "Bearer renewed-jwt");
        timeout(TEST_TIMEOUT, first_trades[index].sender.closed())
            .await
            .unwrap();
        timeout(TEST_TIMEOUT, first_accounts[index].sender.closed())
            .await
            .unwrap();
    }

    // Subscription failures wait for a new session without resetting authentication.
    renewed_trades[0]
        .sender
        .send(Err(Status::unauthenticated("Expired")))
        .await
        .unwrap();
    timeout(TEST_TIMEOUT, renewed_trades[0].sender.closed())
        .await
        .unwrap();
    assert!(
        timeout(Duration::from_millis(100), order_calls.recv())
            .await
            .is_err()
    );
    assert!(book_calls.try_recv().is_err());
    assert_eq!(
        client.jwt.borrow().as_ref().unwrap().authorization,
        "Bearer renewed-jwt"
    );

    renewed_book
        .sender
        .send(Err(Status::unauthenticated("Expired")))
        .await
        .unwrap();
    timeout(TEST_TIMEOUT, renewed_book.sender.closed())
        .await
        .unwrap();
    assert!(
        timeout(Duration::from_millis(100), book_calls.recv())
            .await
            .is_err()
    );
    assert_eq!(
        client.jwt.borrow().as_ref().unwrap().authorization,
        "Bearer renewed-jwt"
    );

    // Unary failures are typed, do not reset JWT and are not retried.
    assert!(matches!(
        client
            .cancel_order(&CancelOrder {
                account_id: "A".into(),
                order_id: "unauthenticated".into(),
            })
            .await,
        Err(TradeAPIError::NotAuthenticated)
    ));
    assert_eq!(
        next_call(&mut unary_calls).await,
        ("unauthenticated".into(), "Bearer renewed-jwt".into())
    );
    let mut rejected = command.clone();
    rejected.client_order_id = "unauthenticated".into();
    assert!(matches!(
        client.place_order(&rejected).await,
        Err(TradeAPIError::NotAuthenticated)
    ));
    next_call(&mut unary_calls).await;
    assert!(unary_calls.try_recv().is_err());
    assert_eq!(
        client.jwt.borrow().as_ref().unwrap().authorization,
        "Bearer renewed-jwt"
    );

    *repo.0.write().await = None;
    client.refresh_authentication();
    let mut sessions = client.jwt.subscribe();
    timeout(TEST_TIMEOUT, async {
        loop {
            if sessions.borrow_and_update().is_none() {
                break;
            }
            sessions.changed().await.unwrap();
        }
    })
    .await
    .unwrap();
    assert!(matches!(
        client.place_order(&command).await,
        Err(TradeAPIError::NotAuthenticated)
    ));
    *repo.0.write().await = Some("replacement-key".into());
    client.refresh_authentication();
    let replacement_book = next_call(&mut book_calls).await;
    assert_eq!(replacement_book.authorization, "Bearer replacement-key-jwt");
    let replacement_orders = next_call(&mut order_calls).await;
    let replacement_trades = next_call(&mut trade_calls).await;
    let replacement_account = next_call(&mut account_calls).await;
    assert_eq!(replacement_orders.account_id, "C");
    assert_eq!(replacement_trades.account_id, "C");
    assert_eq!(replacement_account.account_id, "C");

    // Read-only credentials still receive streams, but cannot send order operations.
    *repo.0.write().await = Some("readonly-key".into());
    client.refresh_authentication();
    assert_eq!(
        next_call(&mut book_calls).await.authorization,
        "Bearer readonly-key-jwt"
    );
    for _ in 0..2 {
        assert_eq!(
            next_call(&mut order_calls).await.authorization,
            "Bearer readonly-key-jwt"
        );
        assert_eq!(
            next_call(&mut trade_calls).await.authorization,
            "Bearer readonly-key-jwt"
        );
        assert_eq!(
            next_call(&mut account_calls).await.authorization,
            "Bearer readonly-key-jwt"
        );
    }
    timeout(TEST_TIMEOUT, replacement_book.sender.closed())
        .await
        .unwrap();
    timeout(TEST_TIMEOUT, replacement_orders.sender.closed())
        .await
        .unwrap();
    timeout(TEST_TIMEOUT, replacement_trades.sender.closed())
        .await
        .unwrap();
    timeout(TEST_TIMEOUT, replacement_account.sender.closed())
        .await
        .unwrap();
    assert!(
        client
            .place_order(&command)
            .await
            .unwrap_err()
            .to_string()
            .contains("read-only")
    );
    assert!(
        client
            .cancel_order(&CancelOrder {
                account_id: "A".into(),
                order_id: "order-123".into()
            })
            .await
            .unwrap_err()
            .to_string()
            .contains("read-only")
    );
    assert!(unary_calls.try_recv().is_err());
    tasks.shutdown().await;
}

// Order and trade recovery

#[tokio::test]
async fn recovery_orders_history_buffering_full_execution_and_query_errors() {
    use RecoveryScenario::*;

    for scenario in [
        Canceled,
        Filled,
        Expired,
        New,
        NotFound,
        Listed,
        OrderError,
        WrongOrder,
        WrongAccount,
        OrdersError,
        HistoryError,
    ] {
        let (renewals, _) = mpsc::unbounded_channel();
        let (books, _) = mpsc::unbounded_channel();
        let (orders, mut order_calls) = mpsc::unbounded_channel();
        let (trades, mut trade_calls) = mpsc::unbounded_channel();
        let (accounts, mut account_calls) = mpsc::unbounded_channel();
        let (unary, _) = mpsc::unbounded_channel();
        let (recovery, mut calls) = mpsc::unbounded_channel();
        let server = FinamServer {
            renewals,
            books,
            token_failures: Default::default(),
            trading: Some(TradingCalls {
                recovery: Some(recovery),
                orders,
                trades,
                accounts,
                unary,
            }),
        };
        let mut tasks = JoinSet::new();
        let endpoint = start_server(
            Server::builder()
                .add_service(AuthServiceServer::new(server.clone()))
                .add_service(OrdersServiceServer::new(server.clone()))
                .add_service(AccountsServiceServer::new(server)),
            &mut tasks,
        )
        .await;
        let snapshot = AccountOrder::new(
            "A".into(),
            "known-order".into(),
            "SBER@MISX".into(),
            Utc::now() - chrono::Duration::hours(1),
        );
        let client = test_client(
            endpoint,
            Arc::new(TestAPIKeyInnerReadRepo::default()),
            TestAccountOrderReadRepo(vec![snapshot.clone()]),
        );
        client.jwt.send_replace(Some(Session {
            authorization: "Bearer recovery-jwt".parse().unwrap(),
            readonly: false,
        }));
        let worker = client.clone();
        tasks.spawn(async move {
            worker.run_trading_stream().await.unwrap();
        });
        let orders = next_call(&mut order_calls).await;
        let trades = next_call(&mut trade_calls).await;
        let _account = next_call(&mut account_calls).await;
        let RecoveryCall::Trades(request, reply) = next_call(&mut calls).await else {
            panic!("history must precede orders");
        };
        assert_eq!(request.account_id, "A");
        assert_eq!(
            request.interval.unwrap().start_time.unwrap().seconds,
            snapshot.created.timestamp()
        );
        // A cancellation arrives first while history is in flight.
        orders
            .sender
            .send(Ok(orders::SubscribeOrdersResponse {
                orders: vec![orders::OrderState {
                    order_id: "live-order".into(),
                    status: orders::OrderStatus::Canceled as i32,
                    ..Default::default()
                }],
            }))
            .await
            .unwrap();
        let trade = proto::AccountTrade {
            trade_id: "execution".into(),
            order_id: snapshot.order_id.clone(),
            account_id: "A".into(),
            symbol: snapshot.trade_ticker.clone(),
            price: Some(ProtoDecimal {
                value: "100".into(),
            }),
            size: Some(ProtoDecimal { value: "1".into() }),
            timestamp: Some(prost_types::Timestamp {
                seconds: Utc::now().timestamp(),
                nanos: 0,
            }),
            ..Default::default()
        };
        trades
            .sender
            .send(Ok(orders::SubscribeTradesResponse {
                trades: vec![trade.clone()],
            }))
            .await
            .unwrap();
        // Wait until both messages have been consumed into the recovery buffer.
        timeout(TEST_TIMEOUT, async {
            while orders.sender.capacity() != 8 || trades.sender.capacity() != 8 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        assert!(
            client
                .trading_event_receiver
                .lock()
                .await
                .try_recv()
                .is_err()
        );
        if scenario == HistoryError {
            reply
                .send(Err(Status::unavailable("history unavailable")))
                .unwrap();
            timeout(TEST_TIMEOUT, orders.sender.closed()).await.unwrap();
            assert!(
                client
                    .trading_event_receiver
                    .lock()
                    .await
                    .try_recv()
                    .is_err()
            );
            tasks.shutdown().await;
            continue;
        }
        // Include an unrelated trade: recovery must only replay known order IDs.
        let mut unrelated = trade.clone();
        unrelated.order_id = "unrelated".into();
        reply
            .send(Ok(accounts::TradesResponse {
                trades: vec![trade, unrelated],
            }))
            .unwrap();
        let RecoveryCall::Orders(reply) = next_call(&mut calls).await else {
            panic!("expected order snapshot");
        };
        if scenario == OrdersError {
            reply
                .send(Err(Status::unavailable("orders unavailable")))
                .unwrap();
            timeout(TEST_TIMEOUT, orders.sender.closed()).await.unwrap();
            assert!(matches!(
                trading_event(&client).await,
                TradingEvent::TradesUpdated(_)
            ));
            assert!(
                client
                    .trading_event_receiver
                    .lock()
                    .await
                    .try_recv()
                    .is_err()
            );
            tasks.shutdown().await;
            continue;
        }
        let status = match scenario {
            Filled | Listed => orders::OrderStatus::Filled,
            Expired => orders::OrderStatus::Expired,
            New => orders::OrderStatus::New,
            NotFound => orders::OrderStatus::Failed,
            Canceled | OrderError | WrongOrder | WrongAccount => orders::OrderStatus::Canceled,
            HistoryError | OrdersError => unreachable!("{scenario:?} ends before GetOrder"),
        };
        let state = orders::OrderState {
            order_id: snapshot.order_id.clone(),
            status: status as i32,
            ..Default::default()
        };
        if scenario == Listed {
            reply
                .send(Ok(orders::OrdersResponse {
                    orders: vec![state],
                }))
                .unwrap();
        } else {
            reply.send(Ok(orders::OrdersResponse::default())).unwrap();
            let RecoveryCall::Order(request, reply) = next_call(&mut calls).await else {
                panic!("expected GetOrder");
            };
            assert_eq!(request.account_id, snapshot.account_id);
            assert_eq!(request.order_id, snapshot.order_id);
            let response = match scenario {
                NotFound => Err(Status::not_found("Order not found")),
                OrderError => Err(Status::unavailable("GetOrder unavailable")),
                WrongOrder => Ok(orders::OrderState {
                    order_id: "other-order".into(),
                    ..state
                }),
                WrongAccount => Ok(orders::OrderState {
                    order: Some(orders::Order {
                        account_id: "other-account".into(),
                        quantity: Some(ProtoDecimal { value: "1".into() }),
                        ..Default::default()
                    }),
                    ..state
                }),
                _ => Ok(state),
            };
            reply.send(response).unwrap();
        }
        if matches!(scenario, OrderError | WrongOrder | WrongAccount) {
            timeout(TEST_TIMEOUT, orders.sender.closed()).await.unwrap();
            assert!(matches!(
                trading_event(&client).await,
                TradingEvent::TradesUpdated(_)
            ));
            assert!(
                client
                    .trading_event_receiver
                    .lock()
                    .await
                    .try_recv()
                    .is_err()
            );
            tasks.shutdown().await;
            continue;
        }
        for _ in 0..2 {
            let TradingEvent::TradesUpdated(event) = trading_event(&client).await else {
                panic!("executions must precede order states");
            };
            assert_eq!(event.trades.len(), 1);
            assert_eq!(event.trades[0].trade_id, "execution");
        }
        let TradingEvent::OrdersUpdated(event) = trading_event(&client).await else {
            panic!()
        };
        assert_eq!(event.orders.len(), 1);
        let restored = &event.orders[0];
        assert_eq!(restored.order_id, snapshot.order_id);
        assert_eq!(
            restored.status,
            OrderStatus::try_from(status as i32).unwrap(),
            "{scenario:?}"
        );
        if scenario == NotFound {
            assert!(
                restored
                    .status_description
                    .as_ref()
                    .unwrap()
                    .contains("Order not found")
            );
        }
        assert_eq!(restored.accept_at, Some(snapshot.created));
        assert_eq!(restored.transact_at, Some(snapshot.created));
        assert_eq!(
            restored.order.as_ref().unwrap().trade_ticker,
            snapshot.trade_ticker
        );
        assert_eq!(
            restored.order.as_ref().unwrap().account_id,
            snapshot.account_id
        );
        assert!(calls.try_recv().is_err()); // Listed orders do not require GetOrder.
        let TradingEvent::OrdersUpdated(event) = trading_event(&client).await else {
            panic!()
        };
        assert_eq!(event.orders[0].order_id, "live-order");
        if scenario == NotFound {
            // NotFound produces a terminal event, then the same subscriptions keep forwarding.
            trades
                .sender
                .send(Ok(orders::SubscribeTradesResponse::default()))
                .await
                .unwrap();
            assert!(matches!(
                trading_event(&client).await,
                TradingEvent::TradesUpdated(_)
            ));
            assert!(order_calls.try_recv().is_err());
        }
        tasks.shutdown().await;
    }
}

// Test servers and fixtures

fn row(price: &str, quantity: &str, bid: bool, action: Action, mpid: &str) -> Row {
    let size = ProtoDecimal {
        value: quantity.into(),
    };
    let now = Utc::now();
    Row {
        price: Some(ProtoDecimal {
            value: price.into(),
        }),
        side: Some(if bid {
            Side::BuySize(size)
        } else {
            Side::SellSize(size)
        }),
        action: action as i32,
        mpid: mpid.into(),
        timestamp: Some(prost_types::Timestamp {
            seconds: now.timestamp(),
            nanos: now.timestamp_subsec_nanos() as i32,
        }),
    }
}

fn snapshot(trade_ticker: &str, bid: &str, ask: &str) -> SubscribeOrderBookResponse {
    SubscribeOrderBookResponse {
        order_book: vec![StreamOrderBook {
            symbol: trade_ticker.into(),
            rows: vec![
                row(bid, "10", true, Action::Add, ""),
                row(ask, "20", false, Action::Add, ""),
            ],
            is_data_snapshot: true,
        }],
    }
}

#[derive(Default)]
struct TestAPIKeyInnerReadRepo(RwLock<Option<String>>);

#[derive(Default)]
struct TestAccountOrderReadRepo(Vec<AccountOrder>);

#[async_trait]
impl AccountOrderReadRepository for TestAccountOrderReadRepo {
    async fn get_orders(&self, account_id: &str) -> Result<Vec<AccountOrder>> {
        Ok(self
            .0
            .iter()
            .filter(|order| order.account_id == account_id)
            .cloned()
            .collect())
    }
}

#[async_trait]
impl APIKeyInnerReadRepository for TestAPIKeyInnerReadRepo {
    async fn get_api_key(&self, key_type: APIKeyType) -> Result<Option<String>> {
        assert_eq!(key_type, APIKeyType::FinamTradeAPI);
        Ok(self.0.read().await.clone())
    }
}

type RenewalSender = mpsc::Sender<Result<SubscribeJwtRenewalResponse, Status>>;

struct BookCall {
    trade_ticker: String,
    authorization: String,
    sender: mpsc::Sender<Result<SubscribeOrderBookResponse, Status>>,
}

#[derive(Clone)]
struct FinamServer {
    renewals: mpsc::UnboundedSender<RenewalSender>,
    books: mpsc::UnboundedSender<BookCall>,
    trading: Option<TradingCalls>,
    token_failures: Arc<RwLock<std::collections::HashMap<String, tonic::Code>>>,
}

async fn start_server(router: Router, tasks: &mut JoinSet<()>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tasks.spawn(async move {
        router
            .serve_with_incoming(TcpListenerStream::new(listener))
            .await
            .unwrap();
    });
    format!("http://{address}")
}

fn test_client(
    entry_point: String,
    keys: Arc<TestAPIKeyInnerReadRepo>,
    account_orders: TestAccountOrderReadRepo,
) -> Arc<TradeAPIImpl> {
    let mut config = Config::new();
    config.trade_api.entry_point = entry_point;
    Arc::new(TradeAPIImpl::new(Arc::new(config), keys, Arc::new(account_orders)).unwrap())
}

#[tonic::async_trait]
impl AuthService for FinamServer {
    async fn auth(&self, request: Request<AuthRequest>) -> Result<Response<AuthResponse>, Status> {
        Ok(Response::new(AuthResponse {
            token: format!("{}-jwt", request.into_inner().secret),
        }))
    }

    async fn token_details(
        &self,
        request: Request<TokenDetailsRequest>,
    ) -> Result<Response<TokenDetailsResponse>, Status> {
        if request.metadata().contains_key("authorization") {
            return Err(Status::invalid_argument(
                "TokenDetails must not include Authorization metadata",
            ));
        }
        let failure = self
            .token_failures
            .read()
            .await
            .get(&request.get_ref().token)
            .copied();
        if let Some(code) = failure {
            return Err(Status::new(code, "Test token check failed"));
        }
        if ![
            "first-key-jwt",
            "renewed-jwt",
            "replacement-key-jwt",
            "readonly-key-jwt",
            "recovery-jwt",
        ]
        .contains(&request.get_ref().token.as_str())
        {
            return Err(Status::invalid_argument("Invalid token in request body"));
        }
        Ok(Response::new(TokenDetailsResponse {
            account_ids: if request.get_ref().token == "replacement-key-jwt" {
                vec!["C".into()]
            } else if request.get_ref().token == "recovery-jwt" {
                vec!["A".into()]
            } else {
                vec!["A".into(), "B".into(), "D".into(), "A".into()]
            },
            readonly: request.get_ref().token == "readonly-key-jwt",
            created_at: None,
            expires_at: Some(prost_types::Timestamp {
                seconds: Utc::now().timestamp() + 300,
                nanos: 0,
            }),
        }))
    }

    type SubscribeJwtRenewalStream = ReceiverStream<Result<SubscribeJwtRenewalResponse, Status>>;

    async fn subscribe_jwt_renewal(
        &self,
        _request: Request<SubscribeJwtRenewalRequest>,
    ) -> Result<Response<Self::SubscribeJwtRenewalStream>, Status> {
        let (sender, receiver) = mpsc::channel(8);
        self.renewals
            .send(sender)
            .map_err(|_| Status::cancelled("Test stopped"))?;
        Ok(Response::new(ReceiverStream::new(receiver)))
    }
}

#[tonic::async_trait]
impl MarketDataService for FinamServer {
    type SubscribeOrderBookStream = ReceiverStream<Result<SubscribeOrderBookResponse, Status>>;

    async fn subscribe_order_book(
        &self,
        request: Request<SubscribeOrderBookRequest>,
    ) -> Result<Response<Self::SubscribeOrderBookStream>, Status> {
        let authorization = request
            .metadata()
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| Status::unauthenticated("Authorization metadata missing"))?
            .to_owned();
        let (sender, receiver) = mpsc::channel(8);
        self.books
            .send(BookCall {
                trade_ticker: request.into_inner().symbol,
                authorization,
                sender,
            })
            .map_err(|_| Status::cancelled("Test stopped"))?;
        Ok(Response::new(ReceiverStream::new(receiver)))
    }
}

#[tonic::async_trait]
impl AssetsService for FinamServer {
    async fn get_asset_params(
        &self,
        request: Request<assets::GetAssetParamsRequest>,
    ) -> Result<Response<assets::GetAssetParamsResponse>, Status> {
        if request.get_ref().symbol == "unauthenticated" {
            return Err(Status::unauthenticated("Expired token"));
        }
        Ok(Response::new(assets::GetAssetParamsResponse {
            symbol: request.get_ref().symbol.clone(),
            account_id: request.get_ref().account_id.clone(),
            is_tradable: Some(true),
        }))
    }

    async fn schedule(
        &self,
        request: Request<assets::ScheduleRequest>,
    ) -> Result<Response<assets::ScheduleResponse>, Status> {
        if request.get_ref().symbol == "unauthenticated" {
            return Err(Status::unauthenticated("Expired token"));
        }
        Ok(Response::new(assets::ScheduleResponse {
            symbol: request.into_inner().symbol,
            sessions: Vec::new(),
        }))
    }
}

async fn next_nonempty_event(events: &dyn MarketDataEventsHandler) -> OrderBookUpdated {
    timeout(TEST_TIMEOUT, async {
        loop {
            let MarketDataEvent::OrderBookUpdated(event) = events.next_event().await.unwrap();
            if !event.bids.is_empty() || !event.asks.is_empty() {
                return event;
            }
        }
    })
    .await
    .unwrap()
}

struct TradingCall<T> {
    account_id: String,
    authorization: String,
    sender: mpsc::Sender<Result<T, Status>>,
}

#[derive(Clone)]
struct TradingCalls {
    recovery: Option<mpsc::UnboundedSender<RecoveryCall>>,
    orders: mpsc::UnboundedSender<TradingCall<orders::SubscribeOrdersResponse>>,
    trades: mpsc::UnboundedSender<TradingCall<orders::SubscribeTradesResponse>>,
    accounts: mpsc::UnboundedSender<TradingCall<accounts::GetAccountResponse>>,
    unary: mpsc::UnboundedSender<(String, String)>,
}

fn record_subscription<T, R>(
    request: Request<R>,
    account_id: String,
    calls: &mpsc::UnboundedSender<TradingCall<T>>,
) -> Result<Response<ReceiverStream<Result<T, Status>>>, Status> {
    let authorization = request
        .metadata()
        .get("authorization")
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    let (sender, receiver) = mpsc::channel(8);
    calls
        .send(TradingCall {
            account_id,
            authorization,
            sender,
        })
        .map_err(|_| Status::cancelled("Test stopped"))?;
    Ok(Response::new(ReceiverStream::new(receiver)))
}

#[tonic::async_trait]
impl OrdersService for FinamServer {
    async fn get_order(
        &self,
        request: Request<orders::GetOrderRequest>,
    ) -> Result<Response<orders::OrderState>, Status> {
        if let Some(calls) = self.trading.as_ref().and_then(|t| t.recovery.as_ref()) {
            assert_eq!(
                request.metadata().get("authorization").unwrap(),
                "Bearer recovery-jwt"
            );
            let (reply, response) = oneshot::channel();
            calls
                .send(RecoveryCall::Order(request.into_inner(), reply))
                .unwrap();
            return response.await.unwrap().map(Response::new);
        }
        Err(Status::not_found("Order not found"))
    }

    async fn get_orders(
        &self,
        request: Request<orders::OrdersRequest>,
    ) -> Result<Response<orders::OrdersResponse>, Status> {
        if let Some(calls) = self.trading.as_ref().and_then(|t| t.recovery.as_ref()) {
            assert_eq!(
                request.metadata().get("authorization").unwrap(),
                "Bearer recovery-jwt"
            );
            let (reply, response) = oneshot::channel();
            calls.send(RecoveryCall::Orders(reply)).unwrap();
            return response.await.unwrap().map(Response::new);
        }
        Ok(Response::new(orders::OrdersResponse::default()))
    }

    type SubscribeOrdersStream = ReceiverStream<Result<orders::SubscribeOrdersResponse, Status>>;
    type SubscribeTradesStream = ReceiverStream<Result<orders::SubscribeTradesResponse, Status>>;

    async fn subscribe_orders(
        &self,
        request: Request<orders::SubscribeOrdersRequest>,
    ) -> Result<Response<Self::SubscribeOrdersStream>, Status> {
        let account = request.get_ref().account_id.clone();
        record_subscription(request, account, &self.trading.as_ref().unwrap().orders)
    }
    async fn subscribe_trades(
        &self,
        request: Request<orders::SubscribeTradesRequest>,
    ) -> Result<Response<Self::SubscribeTradesStream>, Status> {
        let account = request.get_ref().account_id.clone();
        record_subscription(request, account, &self.trading.as_ref().unwrap().trades)
    }
    async fn place_order(
        &self,
        request: Request<orders::Order>,
    ) -> Result<Response<orders::OrderState>, Status> {
        let authorization = request
            .metadata()
            .get("authorization")
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let order = request.into_inner();
        self.trading
            .as_ref()
            .unwrap()
            .unary
            .send((order.client_order_id.clone(), authorization))
            .unwrap();
        if order.client_order_id == "unauthenticated" {
            return Err(Status::unauthenticated("Expired token"));
        }
        if order.client_order_id == "unavailable" {
            return Err(Status::unavailable("Ambiguous result"));
        }
        Ok(Response::new(orders::OrderState {
            order_id: "order-123".into(),
            exec_id: "exec-456".into(),
            status: orders::OrderStatus::New as i32,
            initial_quantity: order.quantity.clone(),
            executed_quantity: Some(ProtoDecimal { value: "0".into() }),
            remaining_quantity: order.quantity.clone(),
            order: Some(order),
            status_description: Some("Accepted".into()),
            ..Default::default()
        }))
    }
    async fn cancel_order(
        &self,
        request: Request<orders::CancelOrderRequest>,
    ) -> Result<Response<orders::OrderState>, Status> {
        let authorization = request
            .metadata()
            .get("authorization")
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let order = request.into_inner();
        self.trading
            .as_ref()
            .unwrap()
            .unary
            .send((order.order_id.clone(), authorization))
            .unwrap();
        if order.order_id == "unauthenticated" {
            return Err(Status::unauthenticated("Expired token"));
        }
        Ok(Response::new(orders::OrderState {
            order_id: order.order_id,
            status: orders::OrderStatus::Canceled as i32,
            ..Default::default()
        }))
    }
}

#[tonic::async_trait]
impl AccountsService for FinamServer {
    async fn trades(
        &self,
        request: Request<accounts::TradesRequest>,
    ) -> Result<Response<accounts::TradesResponse>, Status> {
        if let Some(calls) = self.trading.as_ref().and_then(|t| t.recovery.as_ref()) {
            assert_eq!(
                request.metadata().get("authorization").unwrap(),
                "Bearer recovery-jwt"
            );
            let (reply, response) = oneshot::channel();
            calls
                .send(RecoveryCall::Trades(request.into_inner(), reply))
                .unwrap();
            return response.await.unwrap().map(Response::new);
        }
        Ok(Response::new(accounts::TradesResponse::default()))
    }

    type SubscribeAccountStream = ReceiverStream<Result<accounts::GetAccountResponse, Status>>;

    async fn get_account(
        &self,
        request: Request<accounts::GetAccountRequest>,
    ) -> Result<Response<accounts::GetAccountResponse>, Status> {
        let account_id = request.into_inner().account_id;
        Ok(Response::new(accounts::GetAccountResponse {
            status: if account_id == "D" {
                "ACCOUNT_CLOSED"
            } else {
                "ACCOUNT_ACTIVE"
            }
            .into(),
            r#type: if account_id == "B" { "MC" } else { "FORTS" }.into(),
            equity: (account_id != "B").then(|| ProtoDecimal {
                value: "94399.14".into(),
            }),
            account_id,
            portfolio: Some(accounts::get_account_response::Portfolio::PortfolioForts(
                Default::default(),
            )),
            ..Default::default()
        }))
    }

    async fn subscribe_account(
        &self,
        request: Request<accounts::GetAccountRequest>,
    ) -> Result<Response<Self::SubscribeAccountStream>, Status> {
        let account = request.get_ref().account_id.clone();
        record_subscription(request, account, &self.trading.as_ref().unwrap().accounts)
    }
}

async fn next_call<T>(calls: &mut mpsc::UnboundedReceiver<T>) -> T {
    timeout(TEST_TIMEOUT, calls.recv()).await.unwrap().unwrap()
}

async fn trading_event(client: &TradeAPIImpl) -> TradingEvent {
    timeout(TEST_TIMEOUT, TradingEventsHandler::next_event(client))
        .await
        .unwrap()
        .unwrap()
}

fn place_command() -> PlaceOrder {
    PlaceOrder {
        account_id: "A".into(),
        trade_ticker: "SBER@MISX".into(),
        quantity: Decimal::from(10),
        side: TradingSide::Buy,
        order_type: OrderType::Limit,
        time_in_force: TimeInForce::Day,
        limit_price: Some(Decimal::new(15050, 2)),
        stop_price: None,
        stop_condition: StopCondition::Unspecified,
        legs: Vec::new(),
        client_order_id: String::new(),
        valid_before: ValidBefore::Unspecified,
        comment: "test".into(),
    }
}

#[derive(Debug)]
enum RecoveryCall {
    Trades(
        accounts::TradesRequest,
        oneshot::Sender<Result<accounts::TradesResponse, Status>>,
    ),
    Orders(oneshot::Sender<Result<orders::OrdersResponse, Status>>),
    Order(
        orders::GetOrderRequest,
        oneshot::Sender<Result<orders::OrderState, Status>>,
    ),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RecoveryScenario {
    Canceled,
    Filled,
    Expired,
    New,
    NotFound,
    Listed,
    OrderError,
    WrongOrder,
    WrongAccount,
    OrdersError,
    HistoryError,
}

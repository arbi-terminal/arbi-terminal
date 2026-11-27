use std::future::pending;

use super::*;
use anyhow::Result;
use axum::{
    Json, Router,
    extract::{OriginalUri, State},
    http::{HeaderMap, StatusCode},
    routing::{any, post},
    serve,
};
use chrono::Utc;
use rust_decimal::Decimal;
use serde_json::{Value, from_value, json};
use tokio::{
    io::duplex,
    net::TcpListener,
    spawn,
    sync::{RwLock, oneshot},
    task::{JoinHandle, JoinSet},
};
use tokio_tungstenite::{
    accept_hdr_async,
    tungstenite::{
        handshake::server::{Request, Response},
        protocol::Role,
    },
};

const TEST_TIMEOUT: Duration = Duration::from_secs(5);
const EVENT_TIMEOUT: Duration = Duration::from_secs(1);
const AUTH_TEST_TIMEOUT: Duration = Duration::from_secs(8);

// HTTP and subscriptions

#[tokio::test]
async fn saves_selection_and_sends_rest_request_from_subscription_method() {
    timeout(TEST_TIMEOUT, async {
        let mut rest = rest_server().await;
        let mut config = Config::new();
        config.si.subscribe_spreads_url = rest.http.url("/subscribe");
        let service = SIServiceImpl::new(Arc::new(config), test_client(), test_key_repo());
        authenticate(&service);
        let first = Uuid::new_v4();
        let latest = Uuid::new_v4();
        service
            .subscribe_spreads(&SubscribeSpreads {
                spreads: vec![first],
            })
            .await
            .unwrap();
        assert_eq!(*service.spread_ids.lock().await, vec![first]);
        assert!(rest.requests.try_recv().is_err());
        let socket_id = Uuid::new_v4();
        *service.socket_id.lock().await = Some(socket_id);
        service
            .subscribe_spreads(&SubscribeSpreads {
                spreads: vec![latest],
            })
            .await
            .unwrap();
        let request = rest.requests.recv().await.unwrap();
        assert_eq!(request["socket_id"], socket_id.to_string());
        assert_eq!(request["spreads"], json!([latest]));
        assert_eq!(*service.spread_ids.lock().await, vec![latest]);
        rest.set_response(StatusCode::INTERNAL_SERVER_ERROR, "")
            .await;
        let result = service
            .subscribe_spreads(&SubscribeSpreads {
                spreads: vec![first],
            })
            .await;
        assert!(matches!(
            result.unwrap_err(),
            Error::HttpInternalServiceError { status: 500, .. }
        ));
        assert_eq!(
            rest.requests.recv().await.unwrap()["spreads"],
            json!([first])
        );
        assert_eq!(*service.spread_ids.lock().await, vec![first]);
        rest.set_response(StatusCode::OK, "").await;
        service
            .subscribe_spreads(&SubscribeSpreads {
                spreads: Vec::new(),
            })
            .await
            .unwrap();
        assert_eq!(rest.requests.recv().await.unwrap()["spreads"], json!([]));
        assert!(service.spread_ids.lock().await.is_empty());
        service
            .subscribe_spreads(&SubscribeSpreads {
                spreads: vec![first, latest],
            })
            .await
            .unwrap();
        assert_eq!(*service.spread_ids.lock().await, vec![first, latest]);
        assert_eq!(
            rest.requests.recv().await.unwrap()["spreads"],
            json!([first, latest])
        );
        assert!(rest.requests.try_recv().is_err());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn all_public_methods_classify_http_errors_and_preserve_status_and_body() {
    timeout(TEST_TIMEOUT, async {
        let rest = rest_server().await;
        let mut config = Config::new();
        let endpoint = rest.http.url("/subscribe");
        config.si.get_collections_url = endpoint.clone();
        config.si.get_public_collections_url = endpoint.clone();
        config.si.get_spread_collections_url = endpoint.clone();
        config.si.get_spreads_url = endpoint.clone();
        config.si.get_public_spreads_url = endpoint.clone();
        config.si.get_spread_url = endpoint.clone();
        config.si.get_formula_history_url = endpoint.clone();
        config.si.subscribe_spreads_url = endpoint;
        let service = SIServiceImpl::new(Arc::new(config), test_client(), test_key_repo());
        authenticate(&service);
        *service.socket_id.lock().await = Some(Uuid::new_v4());
        for (status, body) in [
            (StatusCode::BAD_REQUEST, "Unknown collection"),
            (StatusCode::UNAUTHORIZED, "Invalid API key"),
            (StatusCode::FORBIDDEN, "Access denied"),
            (StatusCode::TOO_MANY_REQUESTS, "Rate limit exceeded"),
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                r#"{"error":"SI database unavailable"}"#,
            ),
            (StatusCode::SERVICE_UNAVAILABLE, ""),
        ] {
            rest.set_response(status, body).await;
            let errors = [
                service.get_collections().await.unwrap_err(),
                service.get_public_collections().await.unwrap_err(),
                service
                    .get_spread_collections(&GetSpreadCollections { id: Uuid::nil() })
                    .await
                    .unwrap_err(),
                service
                    .get_spreads(&GetSpreads {
                        collection_id: None,
                    })
                    .await
                    .unwrap_err(),
                service
                    .get_public_spreads(&GetPublicSpreads {
                        collection_id: None,
                    })
                    .await
                    .unwrap_err(),
                service
                    .get_spread(&GetSpread { id: Uuid::nil() })
                    .await
                    .unwrap_err(),
                service
                    .get_formula_history(&GetFormulaHistory {
                        asset_ids: Default::default(),
                        timeframe: crate::api::si::queries::Timeframe::Minute,
                        start: Utc::now(),
                        count: 1,
                        formula: "A-B".into(),
                    })
                    .await
                    .unwrap_err(),
                service
                    .subscribe_spreads(&SubscribeSpreads { spreads: vec![] })
                    .await
                    .unwrap_err(),
            ];
            for error in errors {
                let (error_status, source) = match (status.is_client_error(), error) {
                    (true, Error::HttpServiceError { status, source })
                    | (false, Error::HttpInternalServiceError { status, source }) => {
                        (status, source)
                    }
                    (_, error) => panic!("Wrong error type for HTTP {status}: {error:?}"),
                };
                assert_eq!(error_status, status.as_u16());
                let msg = source.to_string();
                if body.is_empty() {
                    assert!(msg.contains("empty error response"));
                } else {
                    assert_eq!(msg, body);
                }
            }
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn malformed_or_mismatched_json_returns_invalid_response() {
    timeout(TEST_TIMEOUT, async {
        let rest = rest_server().await;
        let mut config = Config::new();
        config.si.get_collections_url = rest.http.url("/subscribe");
        let service = SIServiceImpl::new(Arc::new(config), test_client(), test_key_repo());
        authenticate(&service);
        for body in ["not JSON", r#"{"unexpected":"object instead of array"}"#] {
            rest.set_response(StatusCode::OK, body).await;
            let Error::InvalidResponse { source } = service.get_collections().await.unwrap_err()
            else {
                panic!("Expected InvalidResponse");
            };
            let cause = source.downcast_ref::<reqwest::Error>().unwrap();
            assert!(cause.is_decode(), "{source:#}");
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn http_timeout_returns_internal_error_with_timeout_cause() {
    timeout(TEST_TIMEOUT, async {
        let rest = rest_server().await;
        let mut config = Config::new();
        config.si.get_collections_url = rest.http.url("/slow");
        let client = Client::builder()
            .no_proxy()
            .read_timeout(Duration::from_millis(50))
            .build()
            .unwrap();
        let service = SIServiceImpl::new(Arc::new(config), Arc::new(client), test_key_repo());
        authenticate(&service);
        let Error::Internal { source } = service.get_collections().await.unwrap_err() else {
            panic!("expected an internal error for an HTTP timeout");
        };
        let cause = source.downcast_ref::<reqwest::Error>().unwrap();
        assert!(cause.is_timeout());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn tcp_disconnect_returns_internal_error_with_transport_cause() {
    timeout(TEST_TIMEOUT, async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let mut peer = JoinSet::new();
        peer.spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            drop(stream);
        });
        let mut config = Config::new();
        config.si.get_collections_url = format!("http://{address}");
        let service = SIServiceImpl::new(Arc::new(config), test_client(), test_key_repo());
        authenticate(&service);
        let Error::Internal { source } = service.get_collections().await.unwrap_err() else {
            panic!("expected an internal error for an HTTP transport failure");
        };
        let cause = source.downcast_ref::<reqwest::Error>().unwrap();
        assert!(!cause.is_timeout());
        peer.join_next().await.unwrap().unwrap();
    })
    .await
    .unwrap();
}

// Authentication

#[test]
fn jwt_expiration_controls_refresh_deadline_and_invalid_claims_are_rejected() {
    let token = AccessToken::parse(jwt(900)).unwrap();
    assert!(token.is_valid());
    assert_eq!(token.expires_at - token.refresh_at, AUTH_REFRESH_LEAD);
    assert!(AccessToken::parse(jwt(-1)).is_err());
    assert!(AccessToken::parse("invalid".into()).is_err());
    assert!(AccessToken::parse("e30.eyJzdWIiOiJ1c2VyIn0.signature".into()).is_err());
    assert!(AccessToken::parse("e30.@@@.signature".into()).is_err());
}

#[tokio::test]
async fn key_storage_failures_stay_in_background_and_public_calls_report_not_authenticated() {
    struct FailedKeys;
    #[async_trait]
    impl APIKeyInnerReadRepository for FailedKeys {
        async fn get_api_key(&self, _: APIKeyType) -> Result<Option<String>> {
            anyhow::bail!("key storage unavailable");
        }
    }
    timeout(TEST_TIMEOUT, async {
        let mut config = Config::new();
        config.si.spreads_stream_url = "ftp://localhost".into();
        let service = Arc::new(SIServiceImpl::new(
            Arc::new(config),
            test_client(),
            Arc::new(FailedKeys),
        ));
        let internal: Result<AccessToken> = service.refresh_access_token().await;
        assert_eq!(
            internal.err().unwrap().to_string(),
            "key storage unavailable"
        );
        let internal: Result<()> = service.run_spreads_stream().await;
        assert!(
            internal
                .unwrap_err()
                .to_string()
                .contains("unsupported URL scheme")
        );
        let worker = service.clone();
        let mut tasks = JoinSet::new();
        tasks.spawn(async move { worker.manage_authentication().await });
        service
            .authentication
            .subscribe()
            .wait_for(|state| state.error.is_some())
            .await
            .unwrap();
        let error = service.get_collections().await.unwrap_err();
        assert_not_authenticated(error);
        tasks.shutdown().await;
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn public_requests_use_only_the_current_jwt_without_reading_the_key_store() {
    struct UnusedKeys;
    #[async_trait]
    impl APIKeyInnerReadRepository for UnusedKeys {
        async fn get_api_key(&self, _: APIKeyType) -> Result<Option<String>> {
            panic!("Public SI methods must not read the API key");
        }
    }
    timeout(TEST_TIMEOUT, async {
        let rest = rest_server().await;
        rest.set_response(StatusCode::OK, "[]").await;
        let mut config = Config::new();
        config.si.get_collections_url = rest.http.url("/subscribe");
        let service = SIServiceImpl::new(Arc::new(config), test_client(), Arc::new(UnusedKeys));
        assert_not_authenticated(service.get_collections().await.unwrap_err());
        authenticate(&service);
        assert!(service.get_collections().await.unwrap().is_empty());
        service.authentication.send_modify(|state| {
            state.error = Some(Arc::new(anyhow::anyhow!("private background failure")));
        });
        assert!(service.get_collections().await.unwrap().is_empty());
        service.authentication.send_modify(|state| {
            state.token.as_mut().unwrap().expires_at = Instant::now();
        });
        assert_not_authenticated(service.get_collections().await.unwrap_err());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn public_calls_report_not_authenticated_after_failed_refresh_or_invalid_jwt() {
    timeout(AUTH_TEST_TIMEOUT, async {
        for result in [
            Err(StatusCode::UNAUTHORIZED),
            Err(StatusCode::SERVICE_UNAVAILABLE),
            Ok("invalid".to_owned()),
            Ok(jwt(-1)),
        ] {
            let mut h = auth_harness(Some("test-key")).await;
            h.refreshes
                .recv()
                .await
                .unwrap()
                .reply
                .send(result)
                .unwrap();
            h.service
                .authentication
                .subscribe()
                .wait_for(|state| state.error.is_some())
                .await
                .unwrap();
            assert_not_authenticated(h.service.get_collections().await.unwrap_err());
            assert!(h.requests.try_recv().is_err());
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn all_rest_operations_use_the_cached_bearer_and_refresh_posts_only_the_key() {
    timeout(AUTH_TEST_TIMEOUT, async {
        let mut h = auth_harness(Some("si-test-key")).await;
        let request = h.refreshes.recv().await.unwrap();
        assert_eq!(request.key, "si-test-key");
        let token = jwt(900);
        request.reply.send(Ok(token.clone())).unwrap();
        wait_for_token(&h.service).await;
        let service = &h.service;
        service.get_collections().await.unwrap();
        service.get_public_collections().await.unwrap();
        service
            .get_spread_collections(&GetSpreadCollections { id: Uuid::nil() })
            .await
            .unwrap();
        service
            .get_spreads(&GetSpreads {
                collection_id: None,
            })
            .await
            .unwrap();
        service
            .get_public_spreads(&GetPublicSpreads {
                collection_id: None,
            })
            .await
            .unwrap();
        service
            .get_spread(&GetSpread { id: Uuid::nil() })
            .await
            .unwrap()
            .unwrap();
        service
            .get_formula_history(&GetFormulaHistory {
                asset_ids: Default::default(),
                timeframe: crate::api::si::queries::Timeframe::Minute,
                start: Utc::now(),
                count: 1,
                formula: "A-B".into(),
            })
            .await
            .unwrap();
        *service.socket_id.lock().await = Some(Uuid::new_v4());
        service
            .subscribe_spreads(&SubscribeSpreads {
                spreads: vec![Uuid::new_v4()],
            })
            .await
            .unwrap();
        for path in [
            "/collections",
            "/public-collections",
            "/spread-collections",
            "/spreads",
            "/public-spreads",
            "/spread",
            "/history",
            "/subscribe",
        ] {
            assert_eq!(
                h.requests.recv().await.unwrap(),
                (path.into(), format!("Bearer {token}"))
            );
        }
        assert!(h.refreshes.try_recv().is_err());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn scheduled_refresh_retains_old_token_on_failure_but_never_sends_it_after_expiration() {
    timeout(AUTH_TEST_TIMEOUT, async {
        let mut h = auth_harness(Some("si-test-key")).await;
        let token = jwt(3);
        h.refreshes
            .recv()
            .await
            .unwrap()
            .reply
            .send(Ok(token.clone()))
            .unwrap();
        let expiry = wait_for_token(&h.service).await.expires_at;
        // Short-lived tokens refresh halfway through their lifetime.
        h.refreshes
            .recv()
            .await
            .unwrap()
            .reply
            .send(Err(StatusCode::SERVICE_UNAVAILABLE))
            .unwrap();
        let mut changes = h.service.authentication.subscribe();
        changes
            .wait_for(|state| state.error.is_some())
            .await
            .unwrap();
        h.service.get_collections().await.unwrap();
        assert_eq!(
            h.requests.recv().await.unwrap().1,
            format!("Bearer {token}")
        );
        sleep_until(expiry).await;
        assert_not_authenticated(h.service.get_collections().await.unwrap_err());
        assert!(h.requests.try_recv().is_err());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn saving_replacing_and_removing_key_invalidates_auth_and_ignores_stale_refresh() {
    timeout(AUTH_TEST_TIMEOUT, async {
        let mut h = auth_harness(None).await;
        assert_not_authenticated(h.service.get_collections().await.unwrap_err());
        assert!(h.refreshes.try_recv().is_err());
        h.keys.set(Some("old-key")).await;
        h.service.refresh_authentication();
        let stale = h.refreshes.recv().await.unwrap();
        assert_eq!(stale.key, "old-key");
        h.keys.set(Some("new-key")).await;
        h.service.refresh_authentication();
        let current = h.refreshes.recv().await.unwrap();
        assert_eq!(current.key, "new-key");
        let token = jwt(900);
        current.reply.send(Ok(token.clone())).unwrap();
        wait_for_token(&h.service).await;
        assert_eq!(
            h.service.token().unwrap().authorization.to_str().unwrap(),
            format!("Bearer {token}")
        );
        let _ = stale.reply.send(Ok(jwt(900)));
        h.service.get_collections().await.unwrap();
        assert_eq!(
            h.requests.recv().await.unwrap().1,
            format!("Bearer {token}")
        );
        h.keys.set(None).await;
        h.service.refresh_authentication();
        assert_not_authenticated(h.service.get_collections().await.unwrap_err());
        assert!(h.requests.try_recv().is_err());
    })
    .await
    .unwrap();
}

// WebSocket sessions and events

#[tokio::test]
async fn returns_error_when_connection_closes_or_transport_fails() {
    timeout(TEST_TIMEOUT, async {
        for graceful_close in [true, false] {
            let (client_io, server_io) = duplex(8192);
            let client = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
            let mut server = WebSocketStream::from_raw_socket(server_io, Role::Server, None).await;
            let (sender, _receiver) = unbounded_channel();
            let task = spawn(run_spreads_connection(client, Uuid::new_v4(), sender));
            assert_eq!(
                server.next().await.unwrap().unwrap(),
                Message::Text("ping".into())
            );
            if graceful_close {
                server.close(None).await.unwrap();
            }
            drop(server);
            let error = task
                .await
                .unwrap()
                .expect_err("Session termination must return an error");
            if graceful_close {
                assert!(
                    error.to_string().starts_with("Connection closed:"),
                    "{error}"
                );
            } else {
                assert!(!error.to_string().is_empty());
            }
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn reconnects_and_restores_saved_spread_with_new_socket_id() {
    timeout(TEST_TIMEOUT, async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let mut rest = rest_server().await;
        let mut config = Config::new();
        config.si.subscribe_spreads_url = rest.http.url("/subscribe");
        config.si.refresh_access_token_url = rest.http.url("/refresh-access-token");
        config.si.spreads_stream_url =
            format!("http://{address}/broadcast/spreads-stream?source=test");
        let service = Arc::new(SIServiceImpl::new(
            Arc::new(config),
            test_client(),
            test_key_repo(),
        ));
        let mut spread_id = Uuid::new_v4();
        let mut subscribed_spreads = vec![spread_id, Uuid::new_v4()];
        service
            .subscribe_spreads(&SubscribeSpreads {
                spreads: subscribed_spreads.clone(),
            })
            .await
            .unwrap();
        assert_eq!(*service.socket_id.lock().await, None);
        assert!(rest.requests.try_recv().is_err());
        let worker = service.clone();
        let mut tasks = JoinSet::new();
        tasks.spawn(async move { worker.run().await });
        let mut previous_socket = None;
        let mut previous_authorization = None;
        for reconnect in 0..3 {
            let (mut server, socket_id, authorization) = accept_spreads_socket(&listener).await;
            let subscription = rest.requests.recv().await.unwrap();
            assert_eq!(subscription["socket_id"], socket_id.to_string());
            assert_eq!(subscription["spreads"], json!(subscribed_spreads));
            assert_eq!(*service.socket_id.lock().await, Some(socket_id));
            assert_ne!(Some(socket_id), previous_socket);
            assert_ne!(Some(&authorization), previous_authorization.as_ref());
            previous_socket = Some(socket_id);
            previous_authorization = Some(authorization);

            assert_heartbeat(&mut server).await;
            server
                .send(Message::Text("invalid event".into()))
                .await
                .unwrap();
            server
                .send(Message::Binary(
                    spread_event(spread_id).to_string().into_bytes().into(),
                ))
                .await
                .unwrap();
            let Some(Event::SpreadUpdated(update)) = service.next_event().await else {
                panic!("Expected a spread update");
            };
            assert_eq!(update.id, spread_id);
            assert_eq!(update.variables["spread"], Decimal::from(42));
            if reconnect == 2 {
                server.close(None).await.unwrap();
            } else {
                // Both JWT renewal and API key replacement must reconnect
                // a healthy WS without waiting for a server close.
                if reconnect == 0 {
                    service.authentication.send_modify(|state| {
                        state.token = Some(AccessToken::parse(jwt(900)).unwrap());
                    });
                } else {
                    service.refresh_authentication();
                }
                let _ = server.next().await;
            }
            while service.socket_id.lock().await.is_some() {
                sleep(Duration::from_millis(1)).await;
            }
            assert!(rest.requests.try_recv().is_err());
            if reconnect != 2 {
                spread_id = Uuid::new_v4();
                subscribed_spreads = vec![spread_id, Uuid::new_v4()];
                service
                    .subscribe_spreads(&SubscribeSpreads {
                        spreads: subscribed_spreads.clone(),
                    })
                    .await
                    .unwrap();
                assert!(rest.requests.try_recv().is_err());
            }
        }
        tasks.shutdown().await;
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn forwards_events_for_all_spreads() {
    let service = SIServiceImpl::new(Arc::new(Config::new()), test_client(), test_key_repo());
    let active_spread = Uuid::new_v4();
    let other_spread = Uuid::new_v4();
    *service.spread_ids.lock().await = vec![active_spread];
    let spread_ids = [other_spread, active_spread, other_spread];
    for id in spread_ids {
        service
            .sender
            .send(from_value(spread_event(id)).unwrap())
            .unwrap();
    }
    for id in spread_ids {
        let event = timeout(EVENT_TIMEOUT, service.next_event()).await.unwrap();
        assert!(matches!(event, Some(Event::SpreadUpdated(update)) if update.id == id));
    }
    assert!(service.receiver.lock().await.try_recv().is_err());
}

// Test servers and fixtures

fn assert_not_authenticated(error: Error) {
    assert!(matches!(error, Error::NotAuthenticated));
}

struct TestKeys(RwLock<Option<String>>);

impl TestKeys {
    fn new(key: Option<&str>) -> Self {
        Self(RwLock::new(key.map(str::to_owned)))
    }

    async fn set(&self, key: Option<&str>) {
        *self.0.write().await = key.map(str::to_owned);
    }
}

#[async_trait]
impl APIKeyInnerReadRepository for TestKeys {
    async fn get_api_key(&self, key_type: APIKeyType) -> Result<Option<String>> {
        assert_eq!(key_type, APIKeyType::SIAPI);
        Ok(self.0.read().await.clone())
    }
}

fn test_key_repo() -> Arc<TestKeys> {
    Arc::new(TestKeys::new(Some("test-key")))
}

fn test_client() -> Arc<Client> {
    Arc::new(Client::builder().no_proxy().build().unwrap())
}

fn jwt(lifetime: i64) -> String {
    let payload = json!({"sub": Uuid::nil(), "exp": Utc::now().timestamp() + lifetime, "jti": Uuid::new_v4()});
    format!(
        "e30.{}.signature",
        URL_SAFE_NO_PAD.encode(payload.to_string())
    )
}

fn authenticate(service: &SIServiceImpl) {
    service
        .authentication
        .send_modify(|state| state.token = Some(AccessToken::parse(jwt(900)).unwrap()));
}

async fn wait_for_token(service: &SIServiceImpl) -> AccessToken {
    service
        .authentication
        .subscribe()
        .wait_for(|state| state.token.as_ref().is_some_and(AccessToken::is_valid))
        .await
        .unwrap();
    service.token().unwrap()
}

struct RestState {
    requests: UnboundedSender<Value>,
    response: Mutex<(StatusCode, String)>,
}

struct RestServer {
    http: TestHttpServer,
    state: Arc<RestState>,
    requests: UnboundedReceiver<Value>,
}

impl RestServer {
    async fn set_response(&self, status: StatusCode, body: &str) {
        *self.state.response.lock().await = (status, body.to_owned());
    }
}

struct TestHttpServer {
    base_url: String,
    task: JoinHandle<()>,
}

impl TestHttpServer {
    async fn start(router: Router) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let task = spawn(async move {
            serve(listener, router).await.unwrap();
        });
        Self { base_url, task }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }
}

impl Drop for TestHttpServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn rest_server() -> RestServer {
    let (sender, requests) = unbounded_channel();
    let state = Arc::new(RestState {
        requests: sender,
        response: Mutex::new((StatusCode::OK, String::new())),
    });
    let router = Router::new()
        .route("/slow", axum::routing::get(pending::<StatusCode>))
        .route(
            "/refresh-access-token",
            post(|Json(body): Json<Value>| async move {
                assert_eq!(body, json!({"key": "test-key"}));
                Json(jwt(900))
            }),
        )
        .route(
            "/subscribe",
            post(
                |State(state): State<Arc<RestState>>,
                 headers: HeaderMap,
                 Json(body): Json<Value>| async move {
                    assert!(headers.contains_key(AUTHORIZATION));
                    state.requests.send(body).unwrap();
                    state.response.lock().await.clone()
                },
            )
            .get(
                |State(state): State<Arc<RestState>>, headers: HeaderMap| async move {
                    assert!(headers.contains_key(AUTHORIZATION));
                    state.response.lock().await.clone()
                },
            ),
        )
        .with_state(state.clone());
    RestServer {
        http: TestHttpServer::start(router).await,
        state,
        requests,
    }
}

fn spread_event(id: Uuid) -> Value {
    json!({
        "type": "spread_updated",
        "event": {
            "id": id, "assets": [], "is_ready": true, "status": "Active",
            "variable_names": ["spread"], "variables": {"spread": "42"},
            "eval_error": null, "timestamp": Utc::now(),
        },
    })
}

async fn accept_spreads_socket(
    listener: &TcpListener,
) -> (WebSocketStream<TcpStream>, Uuid, String) {
    let address = listener.local_addr().unwrap();
    let (tcp, _) = listener.accept().await.unwrap();
    let mut metadata = None;
    let server = accept_hdr_async(tcp, |request: &Request, response: Response| {
        let url = Url::parse(&format!("ws://{address}{}", request.uri())).unwrap();
        assert_eq!(url.path(), "/broadcast/spreads-stream");
        assert!(
            url.query_pairs()
                .any(|(key, value)| key == "source" && value == "test")
        );
        assert!(request.headers().get("origin").is_none());
        let authorization = request.headers()["authorization"].to_str().unwrap();
        assert!(authorization.starts_with("Bearer "));
        let (_, socket) = url
            .query_pairs()
            .find(|(key, _)| key == "socket_id")
            .unwrap();
        metadata = Some((Uuid::parse_str(&socket).unwrap(), authorization.to_owned()));
        Ok(response)
    })
    .await
    .unwrap();
    let (socket_id, authorization) = metadata.expect("successful handshake records metadata");
    (server, socket_id, authorization)
}

async fn assert_heartbeat(server: &mut WebSocketStream<TcpStream>) {
    assert_eq!(
        server.next().await.unwrap().unwrap(),
        Message::Text("ping".into())
    );
    for _ in 0..16 {
        server.send(Message::Text("pong".into())).await.unwrap();
        assert_eq!(
            server.next().await.unwrap().unwrap(),
            Message::Text("ping".into())
        );
    }
    server
        .send(Message::Ping(vec![1, 2, 3].into()))
        .await
        .unwrap();
    assert_eq!(
        server.next().await.unwrap().unwrap(),
        Message::Pong(vec![1, 2, 3].into())
    );
}

struct Refresh {
    key: String,
    reply: oneshot::Sender<Result<String, StatusCode>>,
}

struct AuthServerState {
    refreshes: UnboundedSender<Refresh>,
    requests: UnboundedSender<(String, String)>,
}

struct AuthHarness {
    service: Arc<SIServiceImpl>,
    keys: Arc<TestKeys>,
    refreshes: UnboundedReceiver<Refresh>,
    requests: UnboundedReceiver<(String, String)>,
    authentication: JoinHandle<Result<()>>,
    _server: TestHttpServer,
}

impl Drop for AuthHarness {
    fn drop(&mut self) {
        self.authentication.abort();
    }
}

async fn auth_harness(key: Option<&str>) -> AuthHarness {
    let (refreshes, refresh_receiver) = unbounded_channel();
    let (requests, request_receiver) = unbounded_channel();
    let state = Arc::new(AuthServerState {
        refreshes,
        requests,
    });
    let router = Router::new()
        .route("/refresh", post(capture_refresh))
        .fallback(any(capture_authorized_request))
        .with_state(state);
    let server = TestHttpServer::start(router).await;
    let mut config = Config::new();
    config.si.refresh_access_token_url = server.url("/refresh");
    config.si.get_collections_url = server.url("/collections");
    config.si.get_public_collections_url = server.url("/public-collections");
    config.si.get_spread_collections_url = server.url("/spread-collections");
    config.si.get_spreads_url = server.url("/spreads");
    config.si.get_public_spreads_url = server.url("/public-spreads");
    config.si.get_spread_url = server.url("/spread");
    config.si.get_formula_history_url = server.url("/history");
    config.si.subscribe_spreads_url = server.url("/subscribe");
    let keys = Arc::new(TestKeys::new(key));
    let service = Arc::new(SIServiceImpl::new(
        Arc::new(config),
        test_client(),
        keys.clone(),
    ));
    let worker = service.clone();
    let authentication = spawn(async move { worker.manage_authentication().await });
    AuthHarness {
        service,
        keys,
        refreshes: refresh_receiver,
        requests: request_receiver,
        authentication,
        _server: server,
    }
}

async fn capture_refresh(
    State(state): State<Arc<AuthServerState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<String>, StatusCode> {
    assert!(!headers.contains_key(AUTHORIZATION));
    assert_eq!(body.as_object().unwrap().len(), 1);
    let (reply, response) = oneshot::channel();
    state
        .refreshes
        .send(Refresh {
            key: body["key"].as_str().unwrap().to_owned(),
            reply,
        })
        .unwrap();
    response
        .await
        .unwrap_or(Err(StatusCode::INTERNAL_SERVER_ERROR))
        .map(Json)
}

async fn capture_authorized_request(
    State(state): State<Arc<AuthServerState>>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
) -> Json<Value> {
    let authorization = headers[AUTHORIZATION].to_str().unwrap().to_owned();
    state
        .requests
        .send((uri.path().to_owned(), authorization))
        .unwrap();
    Json(match uri.path() {
        "/spread" => json!({
            "id": Uuid::nil(), "name": "Spread", "is_owned": false, "assets": [],
            "formula": "A-B", "display_settings": "", "is_ready": false, "status": "Paused",
            "variable_names": [], "variables": {}, "eval_error": null, "created": Utc::now(),
        }),
        "/history" => json!({"variables": {}}),
        "/subscribe" => json!({}),
        _ => json!([]),
    })
}

use std::{sync::Arc, time::Duration};

use crate::{
    core::ports::si_service::{
        schema::{
            commands::SubscribeSpreads,
            errors::Error,
            events::Event,
            queries::{
                GetFormulaHistory, GetPublicSpreads, GetSpread, GetSpreadCollections, GetSpreads,
            },
            results::{Collection, FormulaHistory, Spread},
        },
        si_service_client::SIServiceClient,
        si_service_events_handler::SIServiceEventsHandler,
    },
    shared::config::Config,
};
use crate::{
    core::{
        application::ports::si_service_inner_client::SIServiceInnerClient,
        ports::api_key_inner_read_repository::APIKeyInnerReadRepository,
    },
    shared::common::APIKeyType,
};
use anyhow::{Context, Result};
use async_trait::async_trait;
use backon::{BackoffBuilder, ExponentialBuilder};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use futures::{SinkExt, StreamExt};
use reqwest::{
    Client, RequestBuilder, Response, Url,
    header::{AUTHORIZATION, HeaderValue},
};
use serde::{Deserialize, Serialize};
use serde_json::{from_slice, from_str};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::TcpStream,
    select,
    sync::{
        Mutex,
        mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
        watch,
    },
    time::{Instant, sleep, sleep_until, timeout},
};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{Error as WebSocketError, Message, client::IntoClientRequest},
};
use tracing::{info, warn};
use uuid::Uuid;

const WS_SEND_TIMEOUT: Duration = Duration::from_secs(5);
const PONG_TIMEOUT: Duration = Duration::from_secs(75);
const REST_TIMEOUT: Duration = Duration::from_secs(10);
const WS_MAX_RETRY_DELAY: Duration = Duration::from_secs(5 * 60);
const AUTH_REFRESH_LEAD: Duration = Duration::from_secs(30);
const AUTH_MAX_RETRY_DELAY: Duration = Duration::from_secs(60);

pub struct SIServiceImpl {
    config: Arc<Config>,
    ws_client: Arc<Client>,
    api_key_inner_read_repo: Arc<dyn APIKeyInnerReadRepository>,
    authentication: watch::Sender<Authentication>,
    reload_authentication: watch::Sender<()>,
    socket_id: Mutex<Option<Uuid>>,
    spread_ids: Mutex<Vec<Uuid>>,
    sender: UnboundedSender<Event>,
    receiver: Mutex<UnboundedReceiver<Event>>,
}

#[derive(Clone)]
struct AccessToken {
    authorization: HeaderValue,
    expires_at: Instant,
    refresh_at: Instant,
}

impl AccessToken {
    fn parse(token: String) -> Result<Self> {
        #[derive(Deserialize)]
        struct Claims {
            exp: i64,
        }
        let parts: Vec<_> = token.split('.').collect();
        if parts.len() != 3 || parts.iter().any(|part| part.is_empty()) {
            anyhow::bail!("SI returned an invalid JWT");
        }
        // The payload is read only to schedule refresh. The server validates
        // the JWT signature when authorizing requests.
        let payload = URL_SAFE_NO_PAD
            .decode(parts[1])
            .context("SI returned an invalid JWT payload")?;
        let claims: Claims =
            serde_json::from_slice(&payload).context("SI JWT expiration is missing or invalid")?;
        let expiry =
            DateTime::from_timestamp(claims.exp, 0).context("SI JWT expiration is invalid")?;
        let lifetime = (expiry - Utc::now())
            .to_std()
            .context("SI returned an expired JWT")?;
        if lifetime.is_zero() {
            anyhow::bail!("SI returned an expired JWT");
        }
        let now = Instant::now();
        let expires_at = now
            .checked_add(lifetime)
            .context("SI JWT expiration is out of range")?;
        let mut authorization = HeaderValue::from_str(&format!("Bearer {token}"))
            .context("SI returned an invalid authorization token")?;
        authorization.set_sensitive(true);
        Ok(Self {
            authorization,
            expires_at,
            refresh_at: expires_at - AUTH_REFRESH_LEAD.min(lifetime / 2),
        })
    }

    fn is_valid(&self) -> bool {
        Instant::now() < self.expires_at
    }
}

#[derive(Clone, Default)]
struct Authentication {
    generation: u64,
    token: Option<AccessToken>,
    error: Option<Arc<anyhow::Error>>,
}

#[derive(Serialize)]
struct SubscribeSpreadsRequest {
    socket_id: Uuid,
    spreads: Vec<Uuid>,
}

#[async_trait]
impl SIServiceClient for SIServiceImpl {
    async fn get_collections(&self) -> Result<Vec<Collection>, Error> {
        let response = self
            .send_authenticated(self.ws_client.get(&self.config.si.get_collections_url))
            .await?;
        let response = check_response(response).await?;
        response.json().await.map_err(request_error)
    }

    async fn get_spread_collections(
        &self,
        q: &GetSpreadCollections,
    ) -> Result<Vec<Collection>, Error> {
        let response = self
            .send_authenticated(self.ws_client.get(format!(
                "{}?id={}",
                self.config.si.get_spread_collections_url, q.id
            )))
            .await?;
        let response = check_response(response).await?;
        response.json().await.map_err(request_error)
    }

    async fn get_spreads(&self, q: &GetSpreads) -> Result<Vec<Spread>, Error> {
        let url = match q.collection_id {
            Some(id) => format!("{}?collection_id={id}", self.config.si.get_spreads_url),
            None => self.config.si.get_spreads_url.clone(),
        };
        let response = self.send_authenticated(self.ws_client.get(url)).await?;
        let response = check_response(response).await?;
        response.json().await.map_err(request_error)
    }

    async fn get_public_collections(&self) -> Result<Vec<Collection>, Error> {
        let response = self
            .send_authenticated(
                self.ws_client
                    .get(&self.config.si.get_public_collections_url),
            )
            .await?;
        let response = check_response(response).await?;
        response.json().await.map_err(request_error)
    }

    async fn get_public_spreads(&self, q: &GetPublicSpreads) -> Result<Vec<Spread>, Error> {
        let url = match q.collection_id {
            Some(id) => format!(
                "{}?collection_id={id}",
                self.config.si.get_public_spreads_url
            ),
            None => self.config.si.get_public_spreads_url.clone(),
        };
        let response = self.send_authenticated(self.ws_client.get(url)).await?;
        let response = check_response(response).await?;
        response.json().await.map_err(request_error)
    }

    async fn get_spread(&self, q: &GetSpread) -> Result<Option<Spread>, Error> {
        let response = self
            .send_authenticated(
                self.ws_client
                    .get(format!("{}?id={}", self.config.si.get_spread_url, q.id)),
            )
            .await?;
        let response = check_response(response).await?;
        response.json().await.map_err(request_error)
    }

    async fn get_formula_history(&self, q: &GetFormulaHistory) -> Result<FormulaHistory, Error> {
        let response = self
            .send_authenticated(
                self.ws_client
                    .post(&self.config.si.get_formula_history_url)
                    .json(q),
            )
            .await?;
        let response = check_response(response).await?;
        response.json().await.map_err(request_error)
    }

    async fn subscribe_spreads(&self, c: &SubscribeSpreads) -> Result<(), Error> {
        *self.spread_ids.lock().await = c.spreads.clone();
        let socket_id = *self.socket_id.lock().await;
        if let Some(socket_id) = socket_id {
            let command = SubscribeSpreadsRequest {
                socket_id,
                spreads: c.spreads.clone(),
            };
            let response = self
                .send_authenticated(
                    self.ws_client
                        .post(&self.config.si.subscribe_spreads_url)
                        .json(&command),
                )
                .await?;
            check_response(response).await?;
            info!(%socket_id, spreads = ?command.spreads, "Spreads subscription accepted");
        }
        Ok(())
    }
}

impl SIServiceInnerClient for SIServiceImpl {
    fn refresh_authentication(&self) {
        self.authentication.send_modify(|state| {
            state.generation = state.generation.wrapping_add(1);
            state.token = None;
            state.error = None;
        });
        self.reload_authentication.send_replace(());
    }
}

#[async_trait]
impl SIServiceEventsHandler for SIServiceImpl {
    async fn next_event(&self) -> Option<Event> {
        self.receiver.lock().await.recv().await
    }
}

impl SIServiceImpl {
    pub fn new(
        config: Arc<Config>,
        ws_client: Arc<Client>,
        api_key_inner_read_repo: Arc<dyn APIKeyInnerReadRepository>,
    ) -> Self {
        let (sender, receiver) = unbounded_channel();
        let (authentication, _) = watch::channel(Authentication::default());
        let (reload_authentication, _) = watch::channel(());
        Self {
            config,
            ws_client,
            api_key_inner_read_repo,
            authentication,
            reload_authentication,
            socket_id: Mutex::new(None),
            spread_ids: Mutex::new(Vec::new()),
            sender,
            receiver: Mutex::new(receiver),
        }
    }

    pub async fn run(&self) -> Result<()> {
        tokio::select! {
            result = self.manage_authentication() => result,
            result = self.run_spreads_stream() => result,
        }
    }

    fn token(&self) -> Result<AccessToken> {
        self.authentication
            .borrow()
            .token
            .clone()
            .filter(AccessToken::is_valid)
            .context("SI has no valid JWT")
    }

    async fn send_authenticated(&self, request: RequestBuilder) -> Result<Response, Error> {
        let token = self.token().map_err(|_| Error::NotAuthenticated)?;
        request
            .header(AUTHORIZATION, token.authorization)
            .timeout(REST_TIMEOUT)
            .send()
            .await
            .map_err(request_error)
    }

    async fn refresh_access_token(&self) -> Result<AccessToken> {
        #[derive(Serialize)]
        struct RefreshAccessToken {
            key: String,
        }
        let key = self
            .api_key_inner_read_repo
            .get_api_key(APIKeyType::SIAPI)
            .await?
            .context("SI API key is not configured")?;
        // This is the only unauthenticated REST request. The key is in its JSON
        // body, never in a URL, JWT cache, or log message.
        let response = self
            .ws_client
            .post(&self.config.si.refresh_access_token_url)
            .timeout(REST_TIMEOUT)
            .json(&RefreshAccessToken { key })
            .send()
            .await
            .context("failed to request SI access token")?;
        let response = check_response(response)
            .await
            .context("SI access token request failed")?;
        let token: String = response
            .json()
            .await
            .context("invalid SI access token response")?;
        AccessToken::parse(token)
    }

    async fn manage_authentication(&self) -> Result<()> {
        let mut reload = self.reload_authentication.subscribe();
        let mut backoff = ExponentialBuilder::default()
            .without_max_times()
            .with_max_delay(AUTH_MAX_RETRY_DELAY)
            .build();
        loop {
            let generation = self.authentication.borrow().generation;
            let result = tokio::select! {
                biased;
                _ = reload.changed() => {
                    backoff = ExponentialBuilder::default().without_max_times()
                        .with_max_delay(AUTH_MAX_RETRY_DELAY).build();
                    continue;
                },
                result = self.refresh_access_token() => result,
            };
            let delay = match result {
                Ok(token) => {
                    let delay = token.refresh_at.saturating_duration_since(Instant::now());
                    self.authentication.send_if_modified(|state| {
                        if state.generation != generation {
                            return false;
                        }
                        state.token = Some(token);
                        state.error = None;
                        true
                    });
                    backoff = ExponentialBuilder::default()
                        .without_max_times()
                        .with_max_delay(AUTH_MAX_RETRY_DELAY)
                        .build();
                    delay
                }
                Err(error) => {
                    warn!(error = %format_args!("{error:#}"), "SI authentication refresh failed");
                    self.authentication.send_if_modified(|state| {
                        if state.generation != generation {
                            return false;
                        }
                        if state.token.as_ref().is_some_and(|token| !token.is_valid()) {
                            state.token = None;
                        }
                        state.error = Some(Arc::new(error));
                        true
                    });
                    backoff.next().unwrap_or(AUTH_MAX_RETRY_DELAY)
                }
            };
            tokio::select! {
                _ = reload.changed() => {
                    backoff = ExponentialBuilder::default().without_max_times()
                        .with_max_delay(AUTH_MAX_RETRY_DELAY).build();
                }
                _ = sleep(delay) => {}
            }
        }
    }

    async fn run_spreads_stream(&self) -> Result<()> {
        let mut url = Url::parse(&self.config.si.spreads_stream_url)
            .context("failed to parse spreads stream URL")?;
        let scheme = match url.scheme() {
            "https" | "wss" => "wss",
            "http" | "ws" => "ws",
            _ => anyhow::bail!("Spreads stream: unsupported URL scheme"),
        };
        url.set_scheme(scheme)
            .map_err(|()| anyhow::anyhow!("Spreads stream: invalid URL"))?;
        let mut authentication = self.authentication.subscribe();
        let retry_policy = || {
            ExponentialBuilder::default()
                .without_max_times()
                .with_max_delay(WS_MAX_RETRY_DELAY)
                .build()
        };
        let mut backoff = retry_policy();
        loop {
            let (token, generation) = loop {
                let state = authentication.borrow_and_update().clone();
                if let Some(token) = state.token.filter(AccessToken::is_valid) {
                    break (token, state.generation);
                }
                authentication
                    .changed()
                    .await
                    .context("SI authentication stopped")?;
            };
            let started = Instant::now();
            let result = {
                let session = self.spreads_session(&url, token.authorization.clone());
                tokio::pin!(session);
                loop {
                    tokio::select! {
                        biased;
                        changed = authentication.changed() => {
                            changed.context("SI authentication stopped")?;
                            let state = authentication.borrow().clone();
                            if state.generation != generation || state.token.as_ref().filter(|token| token.is_valid())
                                .is_none_or(|current| current.authorization != token.authorization) {
                                break Ok(());
                            }
                        }
                        _ = sleep_until(token.expires_at) => break Err(anyhow::anyhow!("SI JWT expired")),
                        result = &mut session => break result,
                    }
                }
            };
            *self.socket_id.lock().await = None;
            if result.is_ok() || started.elapsed() >= Duration::from_secs(30) {
                backoff = retry_policy();
            }
            if let Err(error) = result {
                warn!(error = %format_args!("{error:#}"), "Spreads WebSocket disconnected; reconnecting");
                tokio::select! {
                    changed = authentication.changed() => {
                        changed.context("SI authentication stopped")?;
                        backoff = retry_policy();
                    },
                    _ = sleep(backoff.next().unwrap_or(WS_MAX_RETRY_DELAY)) => {},
                }
            }
        }
    }

    async fn spreads_session(&self, url: &Url, authorization: HeaderValue) -> Result<()> {
        let socket_id = Uuid::new_v4();
        let mut connection_url = url.clone();
        connection_url
            .query_pairs_mut()
            .append_pair("socket_id", &socket_id.to_string());
        let stream = connect_ws(connection_url.as_str(), &authorization)
            .await
            .context("failed to connect spreads WebSocket")?;
        info!(%socket_id, "Spreads WebSocket connected");
        *self.socket_id.lock().await = Some(socket_id);
        let spread_ids = self.spread_ids.lock().await.clone();
        if !spread_ids.is_empty() {
            let command = SubscribeSpreadsRequest {
                socket_id,
                spreads: spread_ids,
            };
            let response = self
                .send_authenticated(
                    self.ws_client
                        .post(&self.config.si.subscribe_spreads_url)
                        .json(&command),
                )
                .await
                .context("failed to restore spreads subscription")?;
            check_response(response)
                .await
                .context("spreads subscription request failed")?;
            info!(%socket_id, spreads = ?command.spreads, "Spreads subscription accepted");
        }
        run_spreads_connection(stream, socket_id, self.sender.clone()).await
    }
}

fn request_error(error: reqwest::Error) -> Error {
    if error.is_timeout() {
        return anyhow::Error::new(error)
            .context("request timed out")
            .into();
    }
    if error.is_decode() {
        return Error::InvalidResponse {
            source: error.into(),
        };
    }
    anyhow::Error::new(error)
        .context("HTTP transport error")
        .into()
}

async fn check_response(response: Response) -> Result<Response, Error> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let http_error = response.error_for_status_ref().err();
    let source = match response.text().await {
        Ok(body) => {
            let message = if body.trim().is_empty() {
                "empty error response".to_owned()
            } else {
                body
            };
            match http_error {
                Some(error) => anyhow::Error::new(error).context(message),
                None => anyhow::Error::msg(message),
            }
        }
        Err(error) => anyhow::Error::new(error).context("failed to read error response"),
    };
    let error = if status.is_client_error() {
        Error::HttpServiceError {
            status: status.as_u16(),
            source,
        }
    } else {
        Error::HttpInternalServiceError {
            status: status.as_u16(),
            source,
        }
    };
    Err(error)
}

async fn connect_ws(
    url: &str,
    authorization: &HeaderValue,
) -> Result<WebSocketStream<MaybeTlsStream<TcpStream>>, WebSocketError> {
    let mut request = url.into_client_request()?;
    request
        .headers_mut()
        .insert(AUTHORIZATION, authorization.clone());
    let (stream, _) = connect_async(request).await?;
    Ok(stream)
}

/// Runs until the session ends; every termination requires reconnection.
async fn run_spreads_connection<S>(
    mut stream: WebSocketStream<S>,
    socket_id: Uuid,
    sender: UnboundedSender<Event>,
) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut send_ping = true;
    let connected_at = Instant::now();
    let mut ping_count = 0u64;
    let mut pong_count = 0u64;
    let mut event_count = 0u64;
    // Until the first pong, allow the same interval from connection.
    let mut last_pong = Instant::now();
    let error = loop {
        // Flush the initial text ping and every response ping before doing other work.
        if send_ping {
            match timeout(WS_SEND_TIMEOUT, stream.send(Message::Text("ping".into()))).await {
                Ok(Ok(())) => {
                    send_ping = false;
                    ping_count += 1;
                }
                Ok(Err(error)) => {
                    break anyhow::Error::new(error).context("failed to send WebSocket heartbeat");
                }
                Err(error) => break anyhow::Error::new(error).context("Heartbeat send timed out"),
            }
        }
        let message = select! {
            _ = sleep_until(last_pong + PONG_TIMEOUT) => {
                break anyhow::anyhow!("No pong received within {} ms", PONG_TIMEOUT.as_millis());
            }
            message = stream.next() => message,
        };
        let event = match message {
            Some(Ok(Message::Text(text))) => {
                if text == "pong" {
                    if pong_count == 0 {
                        info!(%socket_id, elapsed_ms = connected_at.elapsed().as_millis() as u64, "Spreads WebSocket heartbeat confirmed");
                    }
                    pong_count += 1;
                    last_pong = Instant::now();
                    send_ping = true;
                    continue;
                }
                from_str::<Event>(&text)
            }
            Some(Ok(Message::Binary(bytes))) => from_slice::<Event>(&bytes),
            Some(Ok(Message::Pong(_))) => continue,
            Some(Ok(Message::Ping(payload))) => {
                match timeout(WS_SEND_TIMEOUT, stream.send(Message::Pong(payload))).await {
                    Ok(Ok(())) => {}
                    Ok(Err(error)) => {
                        break anyhow::Error::new(error).context("failed to send WebSocket pong");
                    }
                    Err(error) => {
                        break anyhow::Error::new(error)
                            .context("WebSocket ping response timed out");
                    }
                }
                continue;
            }
            Some(Ok(Message::Close(frame))) => {
                break anyhow::anyhow!("Connection closed: {frame:?}");
            }
            Some(Err(error)) => {
                break anyhow::Error::new(error).context("failed to receive WebSocket message");
            }
            None => break anyhow::anyhow!("WebSocket stream ended"),
            _ => continue,
        };
        match event {
            Ok(event) => {
                event_count += 1;
                if let Err(error) = sender.send(event) {
                    break anyhow::Error::new(error).context("Spreads event channel closed");
                }
            }
            Err(error) => warn!(%socket_id, "Invalid spreads event: {error}"),
        }
    };
    info!(
        %socket_id, ping_count, pong_count, event_count,
        last_pong_age_ms = last_pong.elapsed().as_millis() as u64,
        "Spreads WebSocket session ended",
    );
    Err(error)
}

#[cfg(test)]
#[path = "si_service_tests.rs"]
mod tests;

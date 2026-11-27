use std::{sync::Arc, time::Duration};

use crate::shared::common::APIKeyType;
use anyhow::{Context, Result};
use async_trait::async_trait;
use backon::{BackoffBuilder, ExponentialBuilder};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use tokio::{
    sync::{Mutex, mpsc, watch},
    time::{sleep, timeout},
};
use tonic::{
    Code, Request, Status,
    metadata::{Ascii, MetadataValue},
    transport::{Channel, ClientTlsConfig, Endpoint},
};
use tracing::{info, warn};

use super::trade_api_mapping as mapping;

use crate::{
    core::{
        application::ports::tradeapi::{
            schema::{
                commands::{CancelOrder, PlaceOrder, SubscribeOrderBook, UnsubscribeOrderBook},
                errors::Error as TradeAPIError,
                queries::{GetAssetParams, GetAssetSchedule},
                result::{Account, AssetParams, OrderState, ScheduleInterval},
            },
            trade_api_client::TradeAPIClient,
        },
        ports::{
            account_order_read_repository::AccountOrderReadRepository,
            api_key_inner_read_repository::APIKeyInnerReadRepository,
            tradeapi::{
                market_data_events_handler::MarketDataEventsHandler,
                schema::events::{MarketDataEvent, TradingEvent},
                trading_events_handler::TradingEventsHandler,
            },
        },
    },
    shared::config::Config,
};

use super::proto::grpc::tradeapi::v1::{
    accounts::{
        GetAccountRequest, GetAccountResponse, accounts_service_client::AccountsServiceClient,
    },
    assets::assets_service_client::AssetsServiceClient,
    auth::{
        AuthRequest, SubscribeJwtRenewalRequest, TokenDetailsRequest,
        auth_service_client::AuthServiceClient,
    },
    orders::{self, orders_service_client::OrdersServiceClient},
};

pub(super) const RPC_TIMEOUT: Duration = Duration::from_secs(15);
pub(super) const MAX_RETRY_DELAY: Duration = Duration::from_secs(5 * 60);
pub(super) type Authorization = MetadataValue<Ascii>;

#[derive(Clone)]
pub(super) struct Session {
    pub(super) authorization: Authorization,
    pub(super) readonly: bool,
}

pub(super) enum MarketDataCommand {
    SubscribeOrderBook(SubscribeOrderBook),
    UnsubscribeOrderBook(UnsubscribeOrderBook),
}

pub struct TradeAPIImpl {
    pub(super) channel: Channel,
    api_key_inner_read_repo: Arc<dyn APIKeyInnerReadRepository>,
    pub(super) account_order_read_repo: Arc<dyn AccountOrderReadRepository>,
    pub(super) jwt: watch::Sender<Option<Session>>,
    pub(super) reload_authentication: watch::Sender<()>,
    commands: mpsc::UnboundedSender<MarketDataCommand>,
    pub(super) command_receiver: Mutex<mpsc::UnboundedReceiver<MarketDataCommand>>,
    pub(super) sender: mpsc::Sender<MarketDataEvent>,
    event_receiver: Mutex<mpsc::Receiver<MarketDataEvent>>,
    pub(super) trading_sender: mpsc::Sender<TradingEvent>,
    trading_event_receiver: Mutex<mpsc::Receiver<TradingEvent>>,
}

#[async_trait]
impl TradeAPIClient for TradeAPIImpl {
    fn refresh_authentication(&self) {
        self.reload_authentication.send_replace(());
    }

    fn subscribe_order_book(&self, c: &SubscribeOrderBook) -> Result<()> {
        if c.trade_ticker.trim().is_empty() {
            anyhow::bail!("Trade API trade ticker is empty");
        }
        self.commands
            .send(MarketDataCommand::SubscribeOrderBook(c.clone()))
            .context("Trade API command stream closed")
    }

    fn unsubscribe_order_book(&self, c: &UnsubscribeOrderBook) -> Result<()> {
        self.commands
            .send(MarketDataCommand::UnsubscribeOrderBook(c.clone()))
            .context("Trade API command stream closed")
    }

    async fn place_order(&self, c: &PlaceOrder) -> Result<OrderState, TradeAPIError> {
        let session = self.trading_session(&c.account_id)?;
        if c.trade_ticker.trim().is_empty() || c.quantity <= Decimal::ZERO {
            return Err(
                anyhow::anyhow!("Trade API order requires a ticker and positive quantity").into(),
            );
        }
        let mut client = OrdersServiceClient::new(self.channel.clone());
        let request = authorized_request(c.into(), session.authorization.clone());
        let response = timeout(RPC_TIMEOUT, client.place_order(request)).await;
        self.order_result(response)
    }

    async fn cancel_order(&self, c: &CancelOrder) -> Result<OrderState, TradeAPIError> {
        let session = self.trading_session(&c.account_id)?;
        if c.order_id.trim().is_empty() {
            return Err(anyhow::anyhow!("Trade API order ID is empty").into());
        }
        let mut client = OrdersServiceClient::new(self.channel.clone());
        let request = authorized_request(c.into(), session.authorization.clone());
        let response = timeout(RPC_TIMEOUT, client.cancel_order(request)).await;
        self.order_result(response)
    }

    async fn get_accounts(&self) -> Result<Vec<Account>, TradeAPIError> {
        let session = self
            .jwt
            .borrow()
            .clone()
            .ok_or(TradeAPIError::NotAuthenticated)?;
        Ok(self
            .fetch_accounts(&session.authorization)
            .await?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    async fn get_asset_params(&self, q: &GetAssetParams) -> Result<AssetParams, TradeAPIError> {
        let session = self
            .jwt
            .borrow()
            .clone()
            .ok_or(TradeAPIError::NotAuthenticated)?;
        let mut client = AssetsServiceClient::new(self.channel.clone());
        let request = authorized_request(q.into(), session.authorization.clone());
        let response = timeout(RPC_TIMEOUT, client.get_asset_params(request))
            .await
            .context("Trade API GetAssetParams timeout")?
            .map_err(|error| {
                if error.code() == tonic::Code::Unauthenticated {
                    TradeAPIError::NotAuthenticated
                } else {
                    TradeAPIError::Internal {
                        source: anyhow::Error::new(error)
                            .context("Trade API GetAssetParams failed"),
                    }
                }
            })?
            .into_inner();

        Ok(response.into())
    }

    async fn get_asset_schedule(
        &self,
        q: &GetAssetSchedule,
    ) -> Result<Vec<ScheduleInterval>, TradeAPIError> {
        let session = self
            .jwt
            .borrow()
            .clone()
            .ok_or(TradeAPIError::NotAuthenticated)?;
        let mut client = AssetsServiceClient::new(self.channel.clone());
        let request = authorized_request(q.into(), session.authorization.clone());
        let response = timeout(RPC_TIMEOUT, client.schedule(request))
            .await
            .context("Trade API Schedule timeout")?
            .map_err(|error| {
                if error.code() == tonic::Code::Unauthenticated {
                    TradeAPIError::NotAuthenticated
                } else {
                    TradeAPIError::Internal {
                        source: anyhow::Error::new(error).context("Trade API Schedule failed"),
                    }
                }
            })?
            .into_inner();

        response
            .sessions
            .into_iter()
            .map(ScheduleInterval::try_from)
            .collect::<Result<Vec<_>>>()
            .map_err(Into::into)
    }
}

#[async_trait]
impl MarketDataEventsHandler for TradeAPIImpl {
    async fn next_event(&self) -> Option<MarketDataEvent> {
        self.event_receiver.lock().await.recv().await
    }
}

#[async_trait]
impl TradingEventsHandler for TradeAPIImpl {
    async fn next_event(&self) -> Option<TradingEvent> {
        self.trading_event_receiver.lock().await.recv().await
    }
}

impl TradeAPIImpl {
    pub fn new(
        config: Arc<Config>,
        api_key_inner_read_repo: Arc<dyn APIKeyInnerReadRepository>,
        account_order_read_repo: Arc<dyn AccountOrderReadRepository>,
    ) -> Result<Self> {
        let mut endpoint = Endpoint::from_shared(config.trade_api.entry_point.clone())
            .context("invalid Trade API endpoint")?
            .connect_timeout(RPC_TIMEOUT)
            .http2_keep_alive_interval(Duration::from_secs(30))
            .keep_alive_timeout(Duration::from_secs(10))
            .keep_alive_while_idle(true);
        if endpoint.uri().scheme_str() == Some("https") {
            endpoint = endpoint
                .tls_config(ClientTlsConfig::new().with_native_roots())
                .context("failed to configure Trade API TLS")?;
        }
        let (jwt, _) = watch::channel(None);
        let (reload_authentication, _) = watch::channel(());
        let (commands, command_receiver) = mpsc::unbounded_channel();
        let (sender, event_receiver) = mpsc::channel(2_000);
        let (trading_sender, trading_event_receiver) = mpsc::channel(2_000);
        Ok(Self {
            channel: endpoint.connect_lazy(),
            api_key_inner_read_repo,
            account_order_read_repo,
            jwt,
            reload_authentication,
            commands,
            command_receiver: Mutex::new(command_receiver),
            sender,
            event_receiver: Mutex::new(event_receiver),
            trading_sender,
            trading_event_receiver: Mutex::new(trading_event_receiver),
        })
    }

    fn trading_session(&self, account_id: &str) -> Result<Session, TradeAPIError> {
        let session = self
            .jwt
            .borrow()
            .clone()
            .ok_or(TradeAPIError::NotAuthenticated)?;
        if account_id.trim().is_empty() {
            return Err(anyhow::anyhow!("Trade API account ID is empty").into());
        }
        if session.readonly {
            return Err(anyhow::anyhow!("Trade API session is read-only").into());
        }
        Ok(session)
    }

    fn order_result(
        &self,
        response: Result<
            Result<tonic::Response<orders::OrderState>, Status>,
            tokio::time::error::Elapsed,
        >,
    ) -> Result<OrderState, TradeAPIError> {
        // Unary order operations are sent once. A timeout may mean the broker accepted the order.
        let response = response.context("Trade API order RPC timeout; outcome unknown")?;
        match response {
            Ok(response) => OrderState::try_from(response.into_inner())
                .context("failed to decode Trade API order response")
                .map_err(Into::into),
            Err(error) => {
                if error.code() == Code::Unauthenticated {
                    return Err(TradeAPIError::NotAuthenticated);
                }
                Err(anyhow::Error::new(error)
                    .context("Trade API order RPC failed")
                    .into())
            }
        }
    }

    pub(super) async fn fetch_accounts(
        &self,
        authorization: &Authorization,
    ) -> Result<Vec<GetAccountResponse>, TradeAPIError> {
        let token = authorization
            .to_str()
            .context("Trade API authorization is invalid")?
            .strip_prefix("Bearer ")
            .context("Trade API authorization is invalid")?
            .to_owned();
        let mut auth = AuthServiceClient::new(self.channel.clone());
        let response = timeout(
            RPC_TIMEOUT,
            auth.token_details(TokenDetailsRequest { token }),
        )
        .await
        .context("Trade API TokenDetails timeout")?
        .map_err(|error| {
            if error.code() == tonic::Code::Unauthenticated {
                TradeAPIError::NotAuthenticated
            } else {
                TradeAPIError::Internal {
                    source: anyhow::Error::new(error).context("Trade API TokenDetails failed"),
                }
            }
        })?
        .into_inner();
        let mut account_ids = response.account_ids;
        account_ids.sort_unstable();
        account_ids.dedup();
        let mut client = AccountsServiceClient::new(self.channel.clone());
        let mut accounts = Vec::with_capacity(account_ids.len());
        for account_id in account_ids {
            let request =
                authorized_request(GetAccountRequest { account_id }, authorization.clone());
            let account = timeout(RPC_TIMEOUT, client.get_account(request))
                .await
                .context("Trade API GetAccount timeout")?
                .map_err(|error| {
                    if error.code() == tonic::Code::Unauthenticated {
                        TradeAPIError::NotAuthenticated
                    } else {
                        TradeAPIError::Internal {
                            source: anyhow::Error::new(error)
                                .context("Trade API GetAccount failed"),
                        }
                    }
                })?
                .into_inner();
            if account.status == "ACCOUNT_ACTIVE" {
                accounts.push(account);
            }
        }
        Ok(accounts)
    }

    pub async fn run_authentication(&self) -> Result<()> {
        let mut reload = self.reload_authentication.subscribe();
        let mut backoff = retry_policy().build();
        loop {
            let result = tokio::select! {
                biased;
                _ = reload.changed() => {
                    self.jwt.send_replace(None);
                    backoff = retry_policy().build();
                    continue;
                }
                result = self.authentication_session() => result,
            };
            self.jwt.send_replace(None);
            if let Err(error) = result {
                warn!(error = %format_args!("{error:#}"), "Trade API authentication interrupted");
            }
            tokio::select! {
                _ = reload.changed() => backoff = retry_policy().build(),
                _ = sleep(backoff.next().unwrap_or(MAX_RETRY_DELAY)) => {}
            }
        }
    }

    async fn authentication_session(&self) -> Result<()> {
        let Some(api_key) = self
            .api_key_inner_read_repo
            .get_api_key(APIKeyType::FinamTradeAPI)
            .await
            .context("Trade API API key read failed")?
        else {
            info!("Trade API is waiting for an API key");
            return std::future::pending().await;
        };
        let mut auth = AuthServiceClient::new(self.channel.clone());
        let response = timeout(
            RPC_TIMEOUT,
            auth.auth(AuthRequest {
                secret: api_key.clone(),
                source_app_id: String::new(),
            }),
        )
        .await
        .context("Trade API Auth timeout")?
        .context("Trade API Auth failed")?
        .into_inner();
        let mut expires_at = self.set_jwt(&mut auth, response.token).await?;
        let mut renewal = timeout(
            RPC_TIMEOUT,
            auth.subscribe_jwt_renewal(SubscribeJwtRenewalRequest {
                secret: api_key,
                source_app_id: String::new(),
            }),
        )
        .await
        .context("Trade API JWT renewal connection timeout")?
        .context("Trade API SubscribeJwtRenewal failed")?
        .into_inner();
        info!("Trade API authenticated");
        loop {
            let remaining = (expires_at - Utc::now() - chrono::Duration::seconds(1))
                .to_std()
                .context("Trade API JWT expired")?;
            let response = tokio::select! {
                _ = sleep(remaining) => anyhow::bail!("Trade API JWT was not renewed before expiration"),
                response = renewal.message() => response.context("Trade API SubscribeJwtRenewal stream failed")?,
            };
            let response = response.context("Trade API JWT renewal stream closed")?;
            expires_at = self.set_jwt(&mut auth, response.token).await?;
        }
    }

    async fn set_jwt(
        &self,
        auth: &mut AuthServiceClient<Channel>,
        token: String,
    ) -> Result<DateTime<Utc>> {
        if token.is_empty() {
            anyhow::bail!("Trade API returned an empty JWT");
        }
        let mut authorization: Authorization = format!("Bearer {token}")
            .parse()
            .context("Trade API returned invalid token metadata")?;
        authorization.set_sensitive(true);
        let request = Request::new(TokenDetailsRequest { token });
        let response = timeout(RPC_TIMEOUT, auth.token_details(request))
            .await
            .context("Trade API TokenDetails timeout")?
            .context("Trade API TokenDetails failed")?
            .into_inner();
        let expires_at = mapping::timestamp(
            response
                .expires_at
                .context("Trade API JWT expiration is missing")?,
        )?;
        if expires_at <= Utc::now() + chrono::Duration::seconds(1) {
            anyhow::bail!("Trade API returned an expired JWT");
        }
        self.jwt.send_replace(Some(Session {
            authorization,
            readonly: response.readonly,
        }));
        Ok(expires_at)
    }
}

pub(super) fn retry_policy() -> ExponentialBuilder {
    ExponentialBuilder::default()
        .without_max_times()
        .with_max_delay(MAX_RETRY_DELAY)
}

pub(super) fn authorized_request<T>(message: T, authorization: Authorization) -> Request<T> {
    let mut request = Request::new(message);
    request
        .metadata_mut()
        .insert("authorization", authorization);
    request
}

#[cfg(test)]
#[path = "trade_api_tests.rs"]
mod tests;

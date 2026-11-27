use std::{collections::HashMap, sync::Arc, time::Duration};

use anyhow::Result;
use backon::BackoffBuilder;
use tokio::{
    sync::{mpsc, watch},
    task::{AbortHandle, JoinSet},
    time::{Instant, sleep, timeout},
};
use tonic::{Code, Status, transport::Channel};
use tracing::{info, warn};

use super::{
    trade_api_impl::{
        Authorization, MAX_RETRY_DELAY, MarketDataCommand, RPC_TIMEOUT, Session, TradeAPIImpl,
        authorized_request, retry_policy,
    },
    trade_api_mapping as mapping,
};
use crate::core::{
    application::ports::tradeapi::schema::commands::SubscribeOrderBook,
    ports::tradeapi::schema::events::MarketDataEvent,
};
use crate::infrastructure::tradeapi::proto::grpc::tradeapi::v1::marketdata::market_data_service_client::MarketDataServiceClient;

impl TradeAPIImpl {
    pub async fn run_market_data_stream(&self) -> Result<()> {
        let mut commands = self.command_receiver.lock().await;
        let mut subscriptions: HashMap<String, AbortHandle> = HashMap::new();
        let mut streams = JoinSet::new();
        loop {
            tokio::select! {
                Some(command) = commands.recv() => match command {
                    MarketDataCommand::SubscribeOrderBook(command) => {
                        if subscriptions.get(&command.trade_ticker).is_some_and(|task| !task.is_finished()) {
                            continue;
                        }
                        if let Some(previous) = subscriptions.remove(&command.trade_ticker) {
                            previous.abort();
                        }
                        let task = streams.spawn(Self::order_book_worker(
                            self.channel.clone(),
                            command.clone(),
                            self.jwt.subscribe(),
                            self.sender.clone(),
                        ));
                        subscriptions.insert(command.trade_ticker, task);
                    }
                    MarketDataCommand::UnsubscribeOrderBook(command) => {
                        if let Some(task) = subscriptions.remove(&command.trade_ticker) {
                            task.abort();
                        }
                    }
                },
                Some(result) = streams.join_next(), if !streams.is_empty() => {
                    if let Err(error) = result {
                        if !error.is_cancelled() {
                            return Err(anyhow::Error::new(error).context("Trade API stream task failed"));
                        }
                    }
                }
            }
        }
    }

    async fn order_book_worker(
        channel: Channel,
        command: SubscribeOrderBook,
        mut tokens: watch::Receiver<Option<Session>>,
        sender: mpsc::Sender<MarketDataEvent>,
    ) {
        let mut backoff = retry_policy().build();
        loop {
            let authorization = loop {
                let current = tokens.borrow_and_update().clone();
                if let Some(session) = current {
                    break session.authorization;
                }
                info!(
                    trade_ticker = %command.trade_ticker,
                    "Trade API order book subscription is waiting for authentication"
                );
                if tokens.changed().await.is_err() {
                    return;
                }
            };
            let started = Instant::now();
            let result = tokio::select! {
                biased;
                _ = tokens.changed() => None,
                result = Self::read_order_book(channel.clone(), &command, authorization.clone(), &sender) => Some(result),
            };
            let Some(result) = result else {
                backoff = retry_policy().build();
                continue;
            };
            if let Err(error) = result {
                warn!(trade_ticker = %command.trade_ticker, %error, "Trade API order book stream interrupted");
                if error.code() == Code::Unauthenticated {
                    if tokens.changed().await.is_err() {
                        return;
                    }
                    backoff = retry_policy().build();
                    continue;
                }
            }
            if started.elapsed() >= Duration::from_secs(30) {
                backoff = retry_policy().build();
            }
            tokio::select! {
                _ = tokens.changed() => backoff = retry_policy().build(),
                _ = sleep(backoff.next().unwrap_or(MAX_RETRY_DELAY)) => {}
            }
        }
    }

    async fn read_order_book(
        channel: Channel,
        command: &SubscribeOrderBook,
        authorization: Authorization,
        sender: &mpsc::Sender<MarketDataEvent>,
    ) -> Result<(), Status> {
        let mut client = MarketDataServiceClient::new(channel);
        let request = authorized_request(command.into(), authorization);
        // Timeout only the handshake, not the lifetime of the server stream.
        let mut stream = timeout(RPC_TIMEOUT, client.subscribe_order_book(request))
            .await
            .map_err(|_| Status::deadline_exceeded("Order book connection timeout"))??
            .into_inner();
        let mut book = mapping::OrderBookState::new(&command.trade_ticker);
        while let Some(response) = stream.message().await? {
            for update in response.order_book {
                if let Some(update) = book.apply(update).map_err(|error| {
                    let mut status = Status::data_loss(format!("{error:#}"));
                    status.set_source(Arc::from(error.into_boxed_dyn_error()));
                    status
                })? {
                    sender
                        .send(MarketDataEvent::OrderBookUpdated(update))
                        .await
                        .map_err(|_| Status::cancelled("Trade API event receiver closed"))?;
                }
            }
        }
        Err(Status::unavailable("Order book stream closed"))
    }
}

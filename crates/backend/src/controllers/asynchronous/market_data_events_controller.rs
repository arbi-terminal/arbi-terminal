use anyhow::Result;
use futures::future::join_all;
use std::sync::Arc;

use crate::core::{
    api::{
        schema::{
            commands::{OrderBookLevel, UpdateOnOrderBook},
            queries::GetSubscription,
        },
        service::Service,
    },
    ports::tradeapi::{
        market_data_events_handler::MarketDataEventsHandler, schema::events::MarketDataEvent,
    },
};

pub struct MarketDataEventsController {
    events_handler: Arc<dyn MarketDataEventsHandler>,
    service: Arc<dyn Service>,
}

impl MarketDataEventsController {
    pub fn new(
        events_handler: Arc<dyn MarketDataEventsHandler>,
        service: Arc<dyn Service>,
    ) -> Self {
        Self {
            events_handler,
            service,
        }
    }

    async fn logic(&self, event: MarketDataEvent) {
        match event {
            MarketDataEvent::OrderBookUpdated(e) => {
                let recipients = self
                    .service
                    .get_subscription(&GetSubscription {
                        trade_ticker: e.trade_ticker.clone(),
                    })
                    .await;

                let tasks = recipients.iter().map(|id| async {
                    let command = UpdateOnOrderBook {
                        id: *id,
                        trade_ticker: e.trade_ticker.clone(),
                        asks: e
                            .asks
                            .iter()
                            .map(|level| OrderBookLevel {
                                price: level.price,
                                quantity: level.quantity,
                            })
                            .collect(),
                        bids: e
                            .bids
                            .iter()
                            .map(|level| OrderBookLevel {
                                price: level.price,
                                quantity: level.quantity,
                            })
                            .collect(),
                        is_snapshot: e.is_snapshot,
                        timestamp: e.timestamp,
                    };
                    self.service.update_on_order_book(&command).await
                });

                let _ = join_all(tasks).await;
            }
        }
    }

    pub async fn run(&self) -> Result<()> {
        while let Some(event) = self.events_handler.next_event().await {
            self.logic(event).await;
        }
        anyhow::bail!("Market data event stream closed");
    }
}

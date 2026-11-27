use anyhow::Result;
use futures::future::join_all;
use std::sync::Arc;

use crate::{
    api::service::{
        commands::{AccountOrderDescription, Commission, UpdateOnOrderState, UpdateOnTrade},
        queries::GetSubscription,
    },
    core::{
        api::service::Service,
        ports::tradeapi::{
            schema::events::TradingEvent, trading_events_handler::TradingEventsHandler,
        },
    },
};

pub struct TradingEventsController {
    events_handler: Arc<dyn TradingEventsHandler>,
    service: Arc<dyn Service>,
}

impl TradingEventsController {
    pub fn new(events_handler: Arc<dyn TradingEventsHandler>, service: Arc<dyn Service>) -> Self {
        Self {
            events_handler,
            service,
        }
    }

    async fn logic(&self, event: TradingEvent) {
        match event {
            TradingEvent::TradesUpdated(e) => {
                for t in e.trades {
                    let recipients = self
                        .service
                        .get_subscription(&GetSubscription {
                            trade_ticker: t.trade_ticker.clone(),
                        })
                        .await;

                    if t.price.is_some() && t.size.is_some() && t.timestamp.is_some() {
                        let tasks = recipients.iter().map(|id| async {
                            let command = UpdateOnTrade {
                                id: *id,
                                trade_id: t.trade_id.clone(),
                                trade_ticker: t.trade_ticker.clone(),
                                price: t.price.unwrap(),
                                size: t.size.unwrap(),
                                side: t.side,
                                timestamp: t.timestamp.unwrap(),
                                order_id: t.order_id.clone(),
                                account_id: t.account_id.clone(),
                                comment: t.comment.clone(),
                                accrued_interest: t.accrued_interest,
                                currency: t.currency.clone(),
                                commission: t.commission.clone().map(|c| Commission {
                                    value: c.value,
                                    currency: c.currency,
                                }),
                            };

                            self.service.update_on_trade(&command).await
                        });

                        let _ = join_all(tasks).await;
                    }
                }
            }
            TradingEvent::OrdersUpdated(e) => {
                for o in e.orders {
                    if o.order.is_some() {
                        let recipients = self
                            .service
                            .get_subscription(&GetSubscription {
                                trade_ticker: o.order.as_ref().unwrap().trade_ticker.clone(),
                            })
                            .await;

                        if o.transact_at.is_some() {
                            let tasks = recipients.iter().map(|id| async {
                                let command = UpdateOnOrderState {
                                    id: *id,
                                    order_id: o.order_id.clone(),
                                    status: o.status,
                                    order: o
                                        .order
                                        .as_ref()
                                        .map(|order| AccountOrderDescription {
                                            account_id: order.account_id.clone(),
                                            trade_ticker: order.trade_ticker.clone(),
                                        })
                                        .unwrap(),
                                    transact_at: o.transact_at.unwrap(),
                                };

                                self.service.update_on_order_state(&command).await
                            });

                            let _ = join_all(tasks).await;
                        }
                    }
                }
            }
            TradingEvent::AccountUpdated(_) => {}
        }
    }

    pub async fn run(&self) -> Result<()> {
        while let Some(event) = self.events_handler.next_event().await {
            self.logic(event).await;
        }
        anyhow::bail!("Trading event stream closed");
    }
}

use async_trait::async_trait;

use crate::core::ports::tradeapi::schema::events::TradingEvent;

#[async_trait]
pub trait TradingEventsHandler: Send + Sync {
    async fn next_event(&self) -> Option<TradingEvent>;
}

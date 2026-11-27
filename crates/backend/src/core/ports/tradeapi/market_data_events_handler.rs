use async_trait::async_trait;

use crate::core::ports::tradeapi::schema::events::MarketDataEvent;

#[async_trait]
pub trait MarketDataEventsHandler: Send + Sync {
    async fn next_event(&self) -> Option<MarketDataEvent>;
}

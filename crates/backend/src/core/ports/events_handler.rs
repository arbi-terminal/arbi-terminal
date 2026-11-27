use async_trait::async_trait;

use crate::core::api::schema::events::Event;

#[async_trait]
pub trait EventsHandler: Send + Sync {
    async fn next_event(&self) -> Option<Event>;
}

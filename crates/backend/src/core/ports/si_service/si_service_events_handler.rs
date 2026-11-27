use async_trait::async_trait;

use crate::core::ports::si_service::schema::events::Event;

#[async_trait]
pub trait SIServiceEventsHandler: Send + Sync {
    async fn next_event(&self) -> Option<Event>;
}

use crate::core::api::schema::events::Event;
use anyhow::Result;

pub trait EventPublisher: Send + Sync {
    fn publish(&self, event: Event) -> Result<()>;
}

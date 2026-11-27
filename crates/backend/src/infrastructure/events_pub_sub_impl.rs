use anyhow::{Context, Result};
use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};

use crate::{
    core::{
        api::schema::events::Event, application::ports::event_publisher::EventPublisher,
        ports::events_handler::EventsHandler,
    },
    shared::config::Config,
};

pub struct EventsPubSubImpl {
    sender: mpsc::UnboundedSender<Event>,
    receiver: Mutex<mpsc::UnboundedReceiver<Event>>,
}

impl EventPublisher for EventsPubSubImpl {
    fn publish(&self, event: Event) -> Result<()> {
        self.sender.send(event).context("Events stream closed")
    }
}

#[async_trait]
impl EventsHandler for EventsPubSubImpl {
    async fn next_event(&self) -> Option<Event> {
        self.receiver.lock().await.recv().await
    }
}

impl EventsPubSubImpl {
    pub fn new(_config: Arc<Config>) -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();
        Self {
            sender,
            receiver: Mutex::new(receiver),
        }
    }
}

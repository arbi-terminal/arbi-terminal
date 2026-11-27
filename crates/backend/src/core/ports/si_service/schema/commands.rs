use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct SubscribeSpreads {
    pub spreads: Vec<Uuid>,
}

use crate::core::domain::aggregates::cycle::Cycle;
use anyhow::Result;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait CycleReadRepository: Send + Sync {
    async fn get_cycles(&self) -> Result<Vec<Cycle>>;
    async fn get_cycle(&self, id: Uuid) -> Result<Option<Cycle>>;
}

use crate::core::domain::aggregates::cycle::Cycle;
use anyhow::Result;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait CycleWriteRepository: Send + Sync {
    async fn add(&self, s: &Cycle) -> Result<()>;
    async fn update(&self, s: &Cycle) -> Result<()>;
    async fn delete(&self, id: Uuid) -> Result<()>;
}

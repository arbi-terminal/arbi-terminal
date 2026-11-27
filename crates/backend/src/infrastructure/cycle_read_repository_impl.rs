use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::query_scalar;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    core::{
        application::ports::cycle_read_repository::CycleReadRepository,
        domain::aggregates::cycle::Cycle,
    },
    infrastructure::db_impl::DB,
};
pub struct CycleReadRepositoryImpl {
    db: Arc<DB>,
}

#[async_trait]
impl CycleReadRepository for CycleReadRepositoryImpl {
    async fn get_cycles(&self) -> Result<Vec<Cycle>> {
        let cs = query_scalar::<_, String>(
            r#"
            select description
            from cycle
            "#,
        )
        .fetch_all(&self.db.pool)
        .await
        .context("failed to read cycles from database")?;

        cs.iter()
            .map(|c| serde_json::from_str::<Cycle>(c).context("failed to deserialize stored cycle"))
            .collect()
    }

    async fn get_cycle(&self, id: Uuid) -> Result<Option<Cycle>> {
        let c_s = query_scalar::<_, String>(
            r#"
            select description
            from cycle
            where id = ?
            "#,
        )
        .bind(id)
        .fetch_optional(&self.db.pool)
        .await
        .context("failed to read cycle from database")?;

        c_s.map(|c| serde_json::from_str::<Cycle>(&c).context("failed to deserialize stored cycle"))
            .transpose()
    }
}

impl CycleReadRepositoryImpl {
    pub fn new(db: Arc<DB>) -> Self {
        Self { db }
    }
}

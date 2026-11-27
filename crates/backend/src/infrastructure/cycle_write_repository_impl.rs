use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::query;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    core::{
        application::ports::cycle_write_repository::CycleWriteRepository,
        domain::aggregates::cycle::Cycle,
    },
    infrastructure::db_impl::DB,
};
pub struct CycleWriteRepositoryImpl {
    db: Arc<DB>,
}

#[async_trait]
impl CycleWriteRepository for CycleWriteRepositoryImpl {
    async fn add(&self, c: &Cycle) -> Result<()> {
        let json = serde_json::to_string_pretty(c).context("failed to serialize cycle")?;

        query(
            r#"insert into cycle (id, created, status, description) 
                values (?, ?, ?, ?)
            "#,
        )
        .bind(c.id)
        .bind(c.created)
        .bind(c.status.to_string())
        .bind(&json)
        .execute(&self.db.pool)
        .await
        .map(|_| ())
        .context("failed to add cycle to database")
    }

    async fn update(&self, c: &Cycle) -> Result<()> {
        let json = serde_json::to_string_pretty(c).context("failed to serialize cycle")?;

        query(
            r#"update cycle 
                set
                    status = ?,
                    description = ?
                where id = ?
            "#,
        )
        .bind(c.status.to_string())
        .bind(&json)
        .bind(c.id)
        .execute(&self.db.pool)
        .await
        .map(|_| ())
        .context("failed to update cycle in database")
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        query(r#"delete from cycle where id = ?"#)
            .bind(id)
            .execute(&self.db.pool)
            .await
            .map(|_| ())
            .context("failed to delete cycle from database")
    }
}

impl CycleWriteRepositoryImpl {
    pub fn new(db: Arc<DB>) -> Self {
        Self { db }
    }
}

use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::query;
use std::sync::Arc;

use crate::{
    core::{
        application::ports::trade_write_repository::TradeWriteRepository,
        domain::aggregates::trade::Trade,
    },
    infrastructure::db_impl::DB,
};

pub struct TradeWriteRepositoryImpl {
    db: Arc<DB>,
}

#[async_trait]
impl TradeWriteRepository for TradeWriteRepositoryImpl {
    async fn add(&self, t: &Trade) -> Result<()> {
        let json = serde_json::to_string_pretty(t).context("failed to serialize trade")?;

        query(
            r#"insert into trade (id, cycle_id, group_id, synthetic_order_id, description, timestamp)
                values (?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(t.id)
        .bind(t.cycle_id)
        .bind(t.group_id)
        .bind(t.synthetic_order_id)
        .bind(&json)
        .bind(t.timestamp)
        .execute(&self.db.pool)
        .await
        .map(|_| ())
        .context("failed to add trade to database")
    }
}

impl TradeWriteRepositoryImpl {
    pub fn new(db: Arc<DB>) -> Self {
        Self { db }
    }
}

use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::query_scalar;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    core::{
        application::ports::trade_read_repository::TradeReadRepository,
        domain::aggregates::trade::Trade,
    },
    infrastructure::db_impl::DB,
};

pub struct TradeReadRepositoryImpl {
    db: Arc<DB>,
}

#[async_trait]
impl TradeReadRepository for TradeReadRepositoryImpl {
    async fn get_trades(
        &self,
        cycle_id: Uuid,
        synthetic_order_id: Option<Uuid>,
    ) -> Result<Vec<Trade>> {
        let trades = query_scalar::<_, String>(
            r#"
            select description
            from trade
            where cycle_id = ?1
              and (?2 is null or synthetic_order_id = ?2)
            "#,
        )
        .bind(cycle_id)
        .bind(synthetic_order_id)
        .fetch_all(&self.db.pool)
        .await
        .context("failed to read trades from database")?;

        trades
            .iter()
            .map(|t| serde_json::from_str::<Trade>(t).context("failed to deserialize stored trade"))
            .collect()
    }
}

impl TradeReadRepositoryImpl {
    pub fn new(db: Arc<DB>) -> Self {
        Self { db }
    }
}

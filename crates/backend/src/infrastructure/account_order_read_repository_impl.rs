use std::sync::Arc;

use anyhow::{Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::query_as;

use crate::{
    core::{
        domain::aggregates::account_order::AccountOrder,
        ports::account_order_read_repository::AccountOrderReadRepository,
    },
    infrastructure::db_impl::DB,
};

pub struct AccountOrderReadRepositoryImpl {
    db: Arc<DB>,
}

#[async_trait]
impl AccountOrderReadRepository for AccountOrderReadRepositoryImpl {
    async fn get_orders(&self, account_id: &str) -> Result<Vec<AccountOrder>> {
        let orders = query_as::<_, (String, String, String, DateTime<Utc>)>(
            r#"select account_id, order_id, trade_ticker, created
                from account_order
                where account_id = ?
                order by created, order_id
            "#,
        )
        .bind(account_id)
        .fetch_all(&self.db.pool)
        .await
        .context("failed to read stored account orders")?;

        Ok(orders
            .into_iter()
            .map(|(account_id, order_id, trade_ticker, created)| {
                AccountOrder::new(account_id, order_id, trade_ticker, created)
            })
            .collect())
    }
}

impl AccountOrderReadRepositoryImpl {
    pub fn new(db: Arc<DB>) -> Self {
        Self { db }
    }
}

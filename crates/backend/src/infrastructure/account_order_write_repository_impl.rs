use std::sync::Arc;

use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::query;

use crate::{
    core::{
        application::ports::account_order_write_repository::AccountOrderWriteRepository,
        domain::aggregates::account_order::AccountOrder,
    },
    infrastructure::db_impl::DB,
};

pub struct AccountOrderWriteRepositoryImpl {
    db: Arc<DB>,
}

#[async_trait]
impl AccountOrderWriteRepository for AccountOrderWriteRepositoryImpl {
    async fn add(&self, order: &AccountOrder) -> Result<()> {
        query(
            r#"insert into account_order (account_id, order_id, trade_ticker, created)
                values (?, ?, ?, ?)
                on conflict (account_id, order_id) do nothing
            "#,
        )
        .bind(&order.account_id)
        .bind(&order.order_id)
        .bind(&order.trade_ticker)
        .bind(order.created)
        .execute(&self.db.pool)
        .await
        .map(|_| ())
        .context("failed to save account order")
    }

    async fn delete(&self, account_id: &str, order_id: &str) -> Result<()> {
        query("delete from account_order where account_id = ? and order_id = ?")
            .bind(account_id)
            .bind(order_id)
            .execute(&self.db.pool)
            .await
            .map(|_| ())
            .context("failed to delete account order")
    }
}

impl AccountOrderWriteRepositoryImpl {
    pub fn new(db: Arc<DB>) -> Self {
        Self { db }
    }
}

use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::query;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    core::{
        application::ports::subscription_write_repository::SubscriptionWriteRepository,
        domain::aggregates::subscription::Subscription,
    },
    infrastructure::db_impl::DB,
};
pub struct SubscriptionWriteRepositoryImpl {
    db: Arc<DB>,
}

#[async_trait]
impl SubscriptionWriteRepository for SubscriptionWriteRepositoryImpl {
    async fn add_or_update(&self, s: &Subscription) -> Result<()> {
        let mut transaction = self
            .db
            .pool
            .begin()
            .await
            .context("failed to begin subscription transaction")?;

        query(r#"delete from subscription where trade_ticker=?"#)
            .bind(&s.trade_ticker)
            .execute(&mut *transaction)
            .await
            .context("failed to replace subscriptions")?;

        for cycle_id in &s.cycle_ids {
            query(r#"insert into subscription (id, trade_ticker, cycle_id) values (?, ?, ?)"#)
                .bind(Uuid::new_v4())
                .bind(&s.trade_ticker)
                .bind(cycle_id)
                .execute(&mut *transaction)
                .await
                .context("failed to save subscription")?;
        }

        transaction
            .commit()
            .await
            .context("failed to commit subscriptions")
    }

    async fn delete(&self, trade_ticker: &str) -> Result<()> {
        query(r#"delete from subscription where trade_ticker=?"#)
            .bind(trade_ticker)
            .execute(&self.db.pool)
            .await
            .map(|_| ())
            .context("failed to delete subscriptions")
    }
}

impl SubscriptionWriteRepositoryImpl {
    pub fn new(db: Arc<DB>) -> Self {
        Self { db }
    }
}

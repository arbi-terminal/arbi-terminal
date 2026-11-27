use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::{FromRow, query_as};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    core::{
        application::ports::subscription_read_repository::SubscriptionReadRepository,
        domain::aggregates::subscription::Subscription,
    },
    infrastructure::db_impl::DB,
};
pub struct SubscriptionReadRepositoryImpl {
    db: Arc<DB>,
}

#[derive(FromRow, Debug)]
struct CycleToTradeTicker {
    cycle_id: Uuid,
    trade_ticker: String,
}

#[async_trait]
impl SubscriptionReadRepository for SubscriptionReadRepositoryImpl {
    async fn get_all(&self) -> Result<Vec<Subscription>> {
        let sta_s =
            query_as::<_, CycleToTradeTicker>(r#"select cycle_id, trade_ticker from subscription"#)
                .fetch_all(&self.db.pool)
                .await
                .context("failed to read subscriptions from database")?;

        let mut grouped = HashMap::new();

        for sta in sta_s {
            grouped
                .entry(sta.trade_ticker)
                .or_insert_with(Vec::new)
                .push(sta.cycle_id);
        }

        Ok(grouped
            .into_iter()
            .map(|v| Subscription {
                trade_ticker: v.0,
                cycle_ids: v.1.into_iter().collect(),
            })
            .collect())
    }
}

impl SubscriptionReadRepositoryImpl {
    pub fn new(db: Arc<DB>) -> Self {
        Self { db }
    }
}

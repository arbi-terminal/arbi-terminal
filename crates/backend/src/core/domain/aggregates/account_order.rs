use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct AccountOrder {
    pub account_id: String,
    pub order_id: String,
    pub trade_ticker: String,
    pub created: DateTime<Utc>,
}

impl AccountOrder {
    pub fn new(
        account_id: String,
        order_id: String,
        trade_ticker: String,
        created: DateTime<Utc>,
    ) -> Self {
        Self {
            account_id,
            order_id,
            trade_ticker,
            created,
        }
    }
}

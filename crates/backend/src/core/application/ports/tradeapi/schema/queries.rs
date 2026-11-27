#[derive(Debug, Clone)]
pub struct GetAssetParams {
    pub account_id: String,
    pub trade_ticker: String,
}

#[derive(Debug, Clone)]
pub struct GetAssetSchedule {
    pub trade_ticker: String,
}

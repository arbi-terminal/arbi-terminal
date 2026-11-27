use crate::core::application::ports::tradeapi::schema::{
    commands::{CancelOrder, PlaceOrder, SubscribeOrderBook, UnsubscribeOrderBook},
    errors::Error,
    queries::{GetAssetParams, GetAssetSchedule},
    result::{Account, AssetParams, OrderState, ScheduleInterval},
};
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait TradeAPIClient: Send + Sync {
    fn refresh_authentication(&self);

    fn subscribe_order_book(&self, c: &SubscribeOrderBook) -> Result<()>;
    fn unsubscribe_order_book(&self, c: &UnsubscribeOrderBook) -> Result<()>;

    async fn place_order(&self, c: &PlaceOrder) -> Result<OrderState, Error>;
    async fn cancel_order(&self, c: &CancelOrder) -> Result<OrderState, Error>;

    async fn get_accounts(&self) -> Result<Vec<Account>, Error>;
    async fn get_asset_params(&self, q: &GetAssetParams) -> Result<AssetParams, Error>;
    async fn get_asset_schedule(
        &self,
        q: &GetAssetSchedule,
    ) -> Result<Vec<ScheduleInterval>, Error>;
}

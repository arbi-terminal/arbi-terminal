use async_trait::async_trait;

use crate::core::ports::si_service::schema::{
    commands::SubscribeSpreads,
    errors::Error,
    queries::{GetFormulaHistory, GetPublicSpreads, GetSpread, GetSpreadCollections, GetSpreads},
    results::{Collection, FormulaHistory, Spread},
};

#[async_trait]
pub trait SIServiceClient: Send + Sync {
    async fn get_public_collections(&self) -> Result<Vec<Collection>, Error>;
    async fn get_collections(&self) -> Result<Vec<Collection>, Error>;
    async fn get_spread_collections(
        &self,
        q: &GetSpreadCollections,
    ) -> Result<Vec<Collection>, Error>;
    async fn get_public_spreads(&self, q: &GetPublicSpreads) -> Result<Vec<Spread>, Error>;
    async fn get_spreads(&self, q: &GetSpreads) -> Result<Vec<Spread>, Error>;
    async fn get_spread(&self, q: &GetSpread) -> Result<Option<Spread>, Error>;
    async fn get_formula_history(&self, q: &GetFormulaHistory) -> Result<FormulaHistory, Error>;

    async fn subscribe_spreads(&self, c: &SubscribeSpreads) -> Result<(), Error>;
}

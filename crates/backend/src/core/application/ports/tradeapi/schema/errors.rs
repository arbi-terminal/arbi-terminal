#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Trade API is not authenticated")]
    NotAuthenticated,

    #[error("Trade API request failed: {source}")]
    Internal {
        #[from]
        source: anyhow::Error,
    },
}

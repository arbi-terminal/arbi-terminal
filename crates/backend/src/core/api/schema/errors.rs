#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cycle already exists")]
    CycleAlreadyExists,

    #[error("cycle not found")]
    CycleNotFound,

    #[error("asset is already used by an active cycle")]
    AssetAlreadyInUse,

    #[error("Trade API is not authenticated")]
    TradeAPINotAuthenticated,

    #[error("asset is not active")]
    AssetNotActive { source: anyhow::Error },

    #[error("invalid trade formula")]
    InvalidFormula { source: anyhow::Error },

    #[error("at least one synthetic lot size must be positive")]
    NoPositiveSyntheticLot { source: anyhow::Error },

    #[error("invalid group quantities")]
    InvalidGroupQuantity { source: anyhow::Error },

    #[error("{source}")]
    OpeningQtyLimitExceeded { source: anyhow::Error },

    #[error("invalid order quantity")]
    InvalidOrderQuantity { source: anyhow::Error },

    #[error("invalid synthetic lot size")]
    InvalidSyntheticLotSize { source: anyhow::Error },

    #[error("operation is not allowed for the cycle status")]
    InvalidCycleStatus { source: anyhow::Error },

    #[error("group not found")]
    GroupNotFound { source: anyhow::Error },

    #[error("order not found")]
    OrderNotFound { source: anyhow::Error },

    #[error("operation is not allowed for the order status")]
    InvalidOrderStatus { source: anyhow::Error },

    #[error("order kind does not match")]
    OrderKindMismatch { source: anyhow::Error },

    #[error("asset not found")]
    AssetNotFound { source: anyhow::Error },

    #[error("no executing lot")]
    NoExecutingLot { source: anyhow::Error },

    #[error("leg not found")]
    LegNotFound { source: anyhow::Error },

    #[error("operation is not allowed for the leg status")]
    InvalidLegStatus { source: anyhow::Error },

    #[error("order id does not match")]
    OrderIdMismatch { source: anyhow::Error },

    #[error("trade already accounted for")]
    TradeAlreadyAccounted { source: anyhow::Error },

    #[error("Internal service error")]
    Internal {
        #[from]
        source: anyhow::Error,
    },
}

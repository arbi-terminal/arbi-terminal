use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use strum::Display;

// --- Service common enums ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum APIKeyType {
    FinamTradeAPI,
    SIAPI,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeDirection {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderKind {
    Open,
    TakeProfit,
    StopLoss,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display)]
pub enum CycleStatus {
    Active,
    Failed,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display)]
pub enum SyntheticOrderStatus {
    Waiting,
    Executing,
    Failed,
    Finished,
    Deleted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display)]
pub enum ExecutingLegStatus {
    New,
    Placed,
    Failed,
}

// --- Spread Insight Service common enums

#[derive(Debug, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FeeType {
    Currency,
    Index,
    Stock,
    Commodity,
    Percentage,
    StockPerp,
    Digital,
}

// --- Trade API common enums ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Unspecified,
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderType {
    Unspecified,
    Market,
    Limit,
    Stop,
    StopLimit,
    MultiLeg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeInForce {
    Unspecified,
    Day,
    GoodTillCancel,
    GoodTillCrossing,
    Ext,
    OnOpen,
    OnClose,
    Ioc,
    Fok,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StopCondition {
    Unspecified,
    LastUp,
    LastDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidBefore {
    Unspecified,
    EndOfDay,
    GoodTillCancel,
    GoodTillDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderStatus {
    Unspecified,
    New,
    PartiallyFilled,
    Filled,
    DoneForDay,
    Canceled,
    Replaced,
    PendingCancel,
    Rejected,
    Suspended,
    PendingNew,
    Expired,
    Failed,
    Forwarding,
    Wait,
    DeniedByBroker,
    RejectedByExchange,
    Watching,
    Executed,
    Disabled,
    LinkWait,
    SlGuardTime,
    SlExecuted,
    SlForwarding,
    TpGuardTime,
    TpExecuted,
    TpCorrection,
    TpForwarding,
    TpCorrGuardTime,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Portfolio {
    Mc {
        available_cash: Option<Decimal>,
        initial_margin: Option<Decimal>,
        maintenance_margin: Option<Decimal>,
    },
    Mct,
    Forts {
        available_cash: Option<Decimal>,
        money_reserved: Option<Decimal>,
    },
}

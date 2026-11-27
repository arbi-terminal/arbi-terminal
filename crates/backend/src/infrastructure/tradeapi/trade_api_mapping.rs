use crate::{
    core::{
        application::ports::tradeapi::schema::{
            commands::{CancelOrder, OrderLeg as CommandOrderLeg, PlaceOrder, SubscribeOrderBook},
            queries::{GetAssetParams, GetAssetSchedule},
            result::{
                Account as AccountResult, AssetParams, OrderState as OrderResult, ScheduleInterval,
            },
        },
        ports::tradeapi::schema::events::{
            AccountTrade, AccountUpdated, Cash, Commission, Order, OrderBookLevel,
            OrderBookUpdated, OrderLeg, OrderState, OrdersUpdated, Position, SLTPOrder,
            TradesUpdated, TradingEvent,
        },
    },
    infrastructure::tradeapi::proto::{
        google::r#type::{Decimal as ProtoDecimal, Money as ProtoMoney},
        grpc::tradeapi::v1::{
            self as proto, accounts, assets,
            marketdata::{
                StreamOrderBook, SubscribeOrderBookRequest,
                stream_order_book::row::{Action, Side as RowSide},
            },
            orders,
        },
    },
    shared::common::{
        OrderStatus, OrderType, Portfolio, Side, StopCondition, TimeInForce, ValidBefore,
    },
};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use std::collections::BTreeMap;

impl From<&GetAssetParams> for assets::GetAssetParamsRequest {
    fn from(value: &GetAssetParams) -> Self {
        Self {
            symbol: value.trade_ticker.clone(),
            account_id: value.account_id.clone(),
        }
    }
}

impl From<assets::GetAssetParamsResponse> for AssetParams {
    fn from(value: assets::GetAssetParamsResponse) -> Self {
        Self {
            is_tradable: value.is_tradable,
        }
    }
}

impl From<&GetAssetSchedule> for assets::ScheduleRequest {
    fn from(value: &GetAssetSchedule) -> Self {
        Self {
            symbol: value.trade_ticker.clone(),
        }
    }
}

impl TryFrom<assets::schedule_response::Sessions> for ScheduleInterval {
    type Error = anyhow::Error;

    fn try_from(value: assets::schedule_response::Sessions) -> Result<Self> {
        let interval = value
            .interval
            .context("Trade API schedule interval is missing")?;
        Ok(Self {
            r#type: value.r#type,
            start_time: timestamp(
                interval
                    .start_time
                    .context("Trade API schedule start time is missing")?,
            )?,
            end_time: timestamp(
                interval
                    .end_time
                    .context("Trade API schedule end time is missing")?,
            )?,
        })
    }
}

impl From<proto::Side> for Side {
    fn from(value: proto::Side) -> Self {
        match value {
            proto::Side::Unspecified => Self::Unspecified,
            proto::Side::Buy => Self::Buy,
            proto::Side::Sell => Self::Sell,
        }
    }
}

impl From<Side> for proto::Side {
    fn from(value: Side) -> Self {
        match value {
            Side::Unspecified => Self::Unspecified,
            Side::Buy => Self::Buy,
            Side::Sell => Self::Sell,
        }
    }
}

impl TryFrom<i32> for Side {
    type Error = anyhow::Error;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        proto::Side::try_from(value)
            .map(Self::from)
            .context("Unknown Side")
    }
}

impl From<orders::OrderType> for OrderType {
    fn from(value: orders::OrderType) -> Self {
        match value {
            orders::OrderType::Unspecified => Self::Unspecified,
            orders::OrderType::Market => Self::Market,
            orders::OrderType::Limit => Self::Limit,
            orders::OrderType::Stop => Self::Stop,
            orders::OrderType::StopLimit => Self::StopLimit,
            orders::OrderType::MultiLeg => Self::MultiLeg,
        }
    }
}

impl From<OrderType> for orders::OrderType {
    fn from(value: OrderType) -> Self {
        match value {
            OrderType::Unspecified => Self::Unspecified,
            OrderType::Market => Self::Market,
            OrderType::Limit => Self::Limit,
            OrderType::Stop => Self::Stop,
            OrderType::StopLimit => Self::StopLimit,
            OrderType::MultiLeg => Self::MultiLeg,
        }
    }
}

impl TryFrom<i32> for OrderType {
    type Error = anyhow::Error;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        orders::OrderType::try_from(value)
            .map(Self::from)
            .context("Unknown OrderType")
    }
}

impl From<orders::TimeInForce> for TimeInForce {
    fn from(value: orders::TimeInForce) -> Self {
        match value {
            orders::TimeInForce::Unspecified => Self::Unspecified,
            orders::TimeInForce::Day => Self::Day,
            orders::TimeInForce::GoodTillCancel => Self::GoodTillCancel,
            orders::TimeInForce::GoodTillCrossing => Self::GoodTillCrossing,
            orders::TimeInForce::Ext => Self::Ext,
            orders::TimeInForce::OnOpen => Self::OnOpen,
            orders::TimeInForce::OnClose => Self::OnClose,
            orders::TimeInForce::Ioc => Self::Ioc,
            orders::TimeInForce::Fok => Self::Fok,
        }
    }
}

impl From<TimeInForce> for orders::TimeInForce {
    fn from(value: TimeInForce) -> Self {
        match value {
            TimeInForce::Unspecified => Self::Unspecified,
            TimeInForce::Day => Self::Day,
            TimeInForce::GoodTillCancel => Self::GoodTillCancel,
            TimeInForce::GoodTillCrossing => Self::GoodTillCrossing,
            TimeInForce::Ext => Self::Ext,
            TimeInForce::OnOpen => Self::OnOpen,
            TimeInForce::OnClose => Self::OnClose,
            TimeInForce::Ioc => Self::Ioc,
            TimeInForce::Fok => Self::Fok,
        }
    }
}

impl TryFrom<i32> for TimeInForce {
    type Error = anyhow::Error;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        orders::TimeInForce::try_from(value)
            .map(Self::from)
            .context("Unknown TimeInForce")
    }
}

impl From<orders::StopCondition> for StopCondition {
    fn from(value: orders::StopCondition) -> Self {
        match value {
            orders::StopCondition::Unspecified => Self::Unspecified,
            orders::StopCondition::LastUp => Self::LastUp,
            orders::StopCondition::LastDown => Self::LastDown,
        }
    }
}

impl From<StopCondition> for orders::StopCondition {
    fn from(value: StopCondition) -> Self {
        match value {
            StopCondition::Unspecified => Self::Unspecified,
            StopCondition::LastUp => Self::LastUp,
            StopCondition::LastDown => Self::LastDown,
        }
    }
}

impl TryFrom<i32> for StopCondition {
    type Error = anyhow::Error;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        orders::StopCondition::try_from(value)
            .map(Self::from)
            .context("Unknown StopCondition")
    }
}

impl From<orders::ValidBefore> for ValidBefore {
    fn from(value: orders::ValidBefore) -> Self {
        match value {
            orders::ValidBefore::Unspecified => Self::Unspecified,
            orders::ValidBefore::EndOfDay => Self::EndOfDay,
            orders::ValidBefore::GoodTillCancel => Self::GoodTillCancel,
            orders::ValidBefore::GoodTillDate => Self::GoodTillDate,
        }
    }
}

impl From<ValidBefore> for orders::ValidBefore {
    fn from(value: ValidBefore) -> Self {
        match value {
            ValidBefore::Unspecified => Self::Unspecified,
            ValidBefore::EndOfDay => Self::EndOfDay,
            ValidBefore::GoodTillCancel => Self::GoodTillCancel,
            ValidBefore::GoodTillDate => Self::GoodTillDate,
        }
    }
}

impl TryFrom<i32> for ValidBefore {
    type Error = anyhow::Error;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        orders::ValidBefore::try_from(value)
            .map(Self::from)
            .context("Unknown ValidBefore")
    }
}

impl From<orders::OrderStatus> for OrderStatus {
    fn from(value: orders::OrderStatus) -> Self {
        match value {
            orders::OrderStatus::Unspecified => Self::Unspecified,
            orders::OrderStatus::New => Self::New,
            orders::OrderStatus::PartiallyFilled => Self::PartiallyFilled,
            orders::OrderStatus::Filled => Self::Filled,
            orders::OrderStatus::DoneForDay => Self::DoneForDay,
            orders::OrderStatus::Canceled => Self::Canceled,
            orders::OrderStatus::Replaced => Self::Replaced,
            orders::OrderStatus::PendingCancel => Self::PendingCancel,
            orders::OrderStatus::Rejected => Self::Rejected,
            orders::OrderStatus::Suspended => Self::Suspended,
            orders::OrderStatus::PendingNew => Self::PendingNew,
            orders::OrderStatus::Expired => Self::Expired,
            orders::OrderStatus::Failed => Self::Failed,
            orders::OrderStatus::Forwarding => Self::Forwarding,
            orders::OrderStatus::Wait => Self::Wait,
            orders::OrderStatus::DeniedByBroker => Self::DeniedByBroker,
            orders::OrderStatus::RejectedByExchange => Self::RejectedByExchange,
            orders::OrderStatus::Watching => Self::Watching,
            orders::OrderStatus::Executed => Self::Executed,
            orders::OrderStatus::Disabled => Self::Disabled,
            orders::OrderStatus::LinkWait => Self::LinkWait,
            orders::OrderStatus::SlGuardTime => Self::SlGuardTime,
            orders::OrderStatus::SlExecuted => Self::SlExecuted,
            orders::OrderStatus::SlForwarding => Self::SlForwarding,
            orders::OrderStatus::TpGuardTime => Self::TpGuardTime,
            orders::OrderStatus::TpExecuted => Self::TpExecuted,
            orders::OrderStatus::TpCorrection => Self::TpCorrection,
            orders::OrderStatus::TpForwarding => Self::TpForwarding,
            orders::OrderStatus::TpCorrGuardTime => Self::TpCorrGuardTime,
        }
    }
}

impl From<OrderStatus> for orders::OrderStatus {
    fn from(value: OrderStatus) -> Self {
        match value {
            OrderStatus::Unspecified => Self::Unspecified,
            OrderStatus::New => Self::New,
            OrderStatus::PartiallyFilled => Self::PartiallyFilled,
            OrderStatus::Filled => Self::Filled,
            OrderStatus::DoneForDay => Self::DoneForDay,
            OrderStatus::Canceled => Self::Canceled,
            OrderStatus::Replaced => Self::Replaced,
            OrderStatus::PendingCancel => Self::PendingCancel,
            OrderStatus::Rejected => Self::Rejected,
            OrderStatus::Suspended => Self::Suspended,
            OrderStatus::PendingNew => Self::PendingNew,
            OrderStatus::Expired => Self::Expired,
            OrderStatus::Failed => Self::Failed,
            OrderStatus::Forwarding => Self::Forwarding,
            OrderStatus::Wait => Self::Wait,
            OrderStatus::DeniedByBroker => Self::DeniedByBroker,
            OrderStatus::RejectedByExchange => Self::RejectedByExchange,
            OrderStatus::Watching => Self::Watching,
            OrderStatus::Executed => Self::Executed,
            OrderStatus::Disabled => Self::Disabled,
            OrderStatus::LinkWait => Self::LinkWait,
            OrderStatus::SlGuardTime => Self::SlGuardTime,
            OrderStatus::SlExecuted => Self::SlExecuted,
            OrderStatus::SlForwarding => Self::SlForwarding,
            OrderStatus::TpGuardTime => Self::TpGuardTime,
            OrderStatus::TpExecuted => Self::TpExecuted,
            OrderStatus::TpCorrection => Self::TpCorrection,
            OrderStatus::TpForwarding => Self::TpForwarding,
            OrderStatus::TpCorrGuardTime => Self::TpCorrGuardTime,
        }
    }
}

impl TryFrom<i32> for OrderStatus {
    type Error = anyhow::Error;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        orders::OrderStatus::try_from(value)
            .map(Self::from)
            .context("Unknown OrderStatus")
    }
}

impl TryFrom<accounts::get_account_response::Portfolio> for Portfolio {
    type Error = anyhow::Error;

    fn try_from(value: accounts::get_account_response::Portfolio) -> Result<Self, Self::Error> {
        Ok(match value {
            accounts::get_account_response::Portfolio::PortfolioMc(value) => Self::Mc {
                available_cash: value.available_cash.map(Decimal::try_from).transpose()?,
                initial_margin: value.initial_margin.map(Decimal::try_from).transpose()?,
                maintenance_margin: value
                    .maintenance_margin
                    .map(Decimal::try_from)
                    .transpose()?,
            },
            accounts::get_account_response::Portfolio::PortfolioMct(_) => Self::Mct,
            accounts::get_account_response::Portfolio::PortfolioForts(value) => Self::Forts {
                available_cash: value.available_cash.map(Decimal::try_from).transpose()?,
                money_reserved: value.money_reserved.map(Decimal::try_from).transpose()?,
            },
        })
    }
}

impl From<Decimal> for ProtoDecimal {
    fn from(value: Decimal) -> Self {
        Self {
            value: value.to_string(),
        }
    }
}

impl From<&PlaceOrder> for orders::Order {
    fn from(order: &PlaceOrder) -> Self {
        Self {
            account_id: order.account_id.clone(),
            symbol: order.trade_ticker.clone(),
            quantity: Some(ProtoDecimal::from(order.quantity)),
            side: proto::Side::from(order.side) as i32,
            r#type: orders::OrderType::from(order.order_type) as i32,
            time_in_force: orders::TimeInForce::from(order.time_in_force) as i32,
            limit_price: order.limit_price.map(ProtoDecimal::from),
            stop_price: order.stop_price.map(ProtoDecimal::from),
            stop_condition: orders::StopCondition::from(order.stop_condition) as i32,
            legs: order.legs.iter().map(orders::Leg::from).collect(),
            client_order_id: order.client_order_id.clone(),
            valid_before: orders::ValidBefore::from(order.valid_before) as i32,
            comment: order.comment.clone(),
        }
    }
}

impl From<&CommandOrderLeg> for orders::Leg {
    fn from(value: &CommandOrderLeg) -> Self {
        Self {
            symbol: value.trade_ticker.clone(),
            quantity: Some(value.quantity.into()),
            side: proto::Side::from(value.side) as i32,
        }
    }
}

impl TryFrom<orders::Leg> for OrderLeg {
    type Error = anyhow::Error;

    fn try_from(value: orders::Leg) -> Result<Self, Self::Error> {
        Ok(Self {
            trade_ticker: value.symbol,
            quantity: value
                .quantity
                .context("Order leg quantity is missing")?
                .try_into()?,
            side: value.side.try_into()?,
        })
    }
}

impl TryFrom<orders::Order> for Order {
    type Error = anyhow::Error;

    fn try_from(value: orders::Order) -> Result<Self, Self::Error> {
        Ok(Self {
            account_id: value.account_id,
            trade_ticker: value.symbol,
            quantity: Decimal::try_from(
                value
                    .quantity
                    .as_ref()
                    .context("Order quantity is missing")?,
            )?,
            side: value.side.try_into()?,
            order_type: value.r#type.try_into()?,
            time_in_force: value.time_in_force.try_into()?,
            limit_price: value.limit_price.map(Decimal::try_from).transpose()?,
            stop_price: value.stop_price.map(Decimal::try_from).transpose()?,
            stop_condition: value.stop_condition.try_into()?,
            legs: value
                .legs
                .into_iter()
                .map(OrderLeg::try_from)
                .collect::<Result<_>>()?,
            client_order_id: value.client_order_id,
            valid_before: value.valid_before.try_into()?,
            comment: value.comment,
        })
    }
}

impl From<accounts::GetAccountResponse> for AccountResult {
    fn from(value: accounts::GetAccountResponse) -> Self {
        Self {
            account_id: value.account_id,
            r#type: value.r#type,
            equity: value
                .equity
                .and_then(|equity| Decimal::try_from(equity).ok()),
        }
    }
}

impl TryFrom<orders::OrderState> for OrderResult {
    type Error = anyhow::Error;

    fn try_from(value: orders::OrderState) -> Result<Self, Self::Error> {
        Ok(Self {
            order_id: value.order_id,
            exec_id: value.exec_id,
            status: value.status.try_into()?,
            transact_at: value.transact_at.map(timestamp).transpose()?,
            accept_at: value.accept_at.map(timestamp).transpose()?,
            withdraw_at: value.withdraw_at.map(timestamp).transpose()?,
            initial_quantity: value.initial_quantity.map(Decimal::try_from).transpose()?,
            executed_quantity: value.executed_quantity.map(Decimal::try_from).transpose()?,
            remaining_quantity: value
                .remaining_quantity
                .map(Decimal::try_from)
                .transpose()?,
            triggered_order_id: value.triggered_order_id,
            status_description: value.status_description,
        })
    }
}

impl TryFrom<orders::OrderState> for OrderState {
    type Error = anyhow::Error;

    fn try_from(value: orders::OrderState) -> Result<Self, Self::Error> {
        Ok(Self {
            order_id: value.order_id,
            exec_id: value.exec_id,
            status: value.status.try_into()?,
            order: value.order.map(Order::try_from).transpose()?,
            transact_at: value.transact_at.map(timestamp).transpose()?,
            accept_at: value.accept_at.map(timestamp).transpose()?,
            withdraw_at: value.withdraw_at.map(timestamp).transpose()?,
            initial_quantity: value.initial_quantity.map(Decimal::try_from).transpose()?,
            executed_quantity: value.executed_quantity.map(Decimal::try_from).transpose()?,
            remaining_quantity: value
                .remaining_quantity
                .map(Decimal::try_from)
                .transpose()?,
            sltp_order: value.sltp_order.map(SLTPOrder::try_from).transpose()?,
            triggered_order_id: value.triggered_order_id,
            status_description: value.status_description,
        })
    }
}

impl TryFrom<orders::SltpOrder> for SLTPOrder {
    type Error = anyhow::Error;

    fn try_from(value: orders::SltpOrder) -> Result<Self, Self::Error> {
        Ok(Self {
            account_id: value.account_id,
            trade_ticker: value.symbol,
            side: value.side.try_into()?,
            quantity_sl: value.quantity_sl.map(Decimal::try_from).transpose()?,
            sl_price: value.sl_price.map(Decimal::try_from).transpose()?,
            limit_price: value.limit_price.map(Decimal::try_from).transpose()?,
            quantity_tp: value.quantity_tp.map(Decimal::try_from).transpose()?,
            tp_price: value.tp_price.map(Decimal::try_from).transpose()?,
            tp_guard_spread: value.tp_guard_spread.map(Decimal::try_from).transpose()?,
            tp_spread_measure: value.tp_spread_measure,
            client_order_id: value.client_order_id,
            valid_before: value.valid_before.try_into()?,
            valid_expiry_time: value.valid_expiry_time.map(timestamp).transpose()?,
            comment: value.comment,
            sl_qty_measure: value.sl_qty_measure,
            tp_qty_measure: value.tp_qty_measure,
            sl_guard_time: value.sl_guard_time,
            tp_guard_time: value.tp_guard_time,
        })
    }
}

impl TryFrom<proto::AccountTrade> for AccountTrade {
    type Error = anyhow::Error;

    fn try_from(value: proto::AccountTrade) -> Result<Self, Self::Error> {
        Ok(Self {
            trade_id: value.trade_id,
            trade_ticker: value.symbol,
            price: value.price.map(Decimal::try_from).transpose()?,
            size: value.size.map(Decimal::try_from).transpose()?,
            side: value.side.try_into()?,
            timestamp: value.timestamp.map(timestamp).transpose()?,
            order_id: value.order_id,
            account_id: value.account_id,
            comment: value.comment,
            accrued_interest: value.accrued_interest.map(Decimal::try_from).transpose()?,
            currency: value.currency,
            commission: value.commission.map(Commission::try_from).transpose()?,
        })
    }
}

impl TryFrom<proto::account_trade::Commission> for Commission {
    type Error = anyhow::Error;

    fn try_from(value: proto::account_trade::Commission) -> Result<Self, Self::Error> {
        Ok(Self {
            value: value.value.map(Decimal::try_from).transpose()?,
            currency: value.currency,
        })
    }
}

impl TryFrom<accounts::Position> for Position {
    type Error = anyhow::Error;

    fn try_from(value: accounts::Position) -> Result<Self, Self::Error> {
        Ok(Self {
            trade_ticker: value.symbol,
            quantity: value.quantity.map(Decimal::try_from).transpose()?,
            average_price: value.average_price.map(Decimal::try_from).transpose()?,
            current_price: value.current_price.map(Decimal::try_from).transpose()?,
            maintenance_margin: value
                .maintenance_margin
                .map(Decimal::try_from)
                .transpose()?,
            daily_pnl: value.daily_pnl.map(Decimal::try_from).transpose()?,
            unrealized_pnl: value.unrealized_pnl.map(Decimal::try_from).transpose()?,
            current_price_currency: value.current_price_currency,
            average_price_currency: value.average_price_currency,
        })
    }
}

impl TryFrom<ProtoMoney> for Cash {
    type Error = anyhow::Error;

    fn try_from(value: ProtoMoney) -> Result<Self, Self::Error> {
        if !(-999_999_999..=999_999_999).contains(&value.nanos)
            || (value.units > 0 && value.nanos < 0)
            || (value.units < 0 && value.nanos > 0)
        {
            anyhow::bail!("Invalid account cash amount");
        }
        Ok(Self {
            currency: value.currency_code,
            amount: Decimal::from(value.units) + Decimal::new(i64::from(value.nanos), 9),
        })
    }
}

impl TryFrom<accounts::GetAccountResponse> for AccountUpdated {
    type Error = anyhow::Error;

    fn try_from(value: accounts::GetAccountResponse) -> Result<Self, Self::Error> {
        Ok(Self {
            account_id: value.account_id,
            account_type: value.r#type,
            status: value.status,
            equity: value.equity.map(Decimal::try_from).transpose()?,
            unrealized_profit: value.unrealized_profit.map(Decimal::try_from).transpose()?,
            positions: value
                .positions
                .into_iter()
                .map(Position::try_from)
                .collect::<Result<_>>()?,
            cash: value
                .cash
                .into_iter()
                .map(Cash::try_from)
                .collect::<Result<_>>()?,
            portfolio: value.portfolio.map(Portfolio::try_from).transpose()?,
            open_account_date: value.open_account_date.map(timestamp).transpose()?,
            first_trade_date: value.first_trade_date.map(timestamp).transpose()?,
            first_non_trade_date: value.first_non_trade_date.map(timestamp).transpose()?,
        })
    }
}

impl From<&SubscribeOrderBook> for SubscribeOrderBookRequest {
    fn from(command: &SubscribeOrderBook) -> Self {
        Self {
            symbol: command.trade_ticker.clone(),
        }
    }
}

impl From<&CancelOrder> for orders::CancelOrderRequest {
    fn from(command: &CancelOrder) -> Self {
        Self {
            account_id: command.account_id.clone(),
            order_id: command.order_id.clone(),
        }
    }
}

pub(super) fn orders_updated(
    response: orders::SubscribeOrdersResponse,
    account_id: &str,
) -> Result<TradingEvent> {
    let orders = response
        .orders
        .into_iter()
        .map(OrderState::try_from)
        .collect::<Result<Vec<_>>>()?;
    if orders.iter().any(|order| {
        order
            .order
            .as_ref()
            .is_some_and(|order| order.account_id != account_id)
            || order
                .sltp_order
                .as_ref()
                .is_some_and(|order| order.account_id != account_id)
    }) {
        anyhow::bail!("Unexpected order account");
    }
    Ok(TradingEvent::OrdersUpdated(OrdersUpdated {
        account_id: account_id.into(),
        orders,
    }))
}

pub(super) fn trades_updated(
    response: orders::SubscribeTradesResponse,
    account_id: &str,
) -> Result<TradingEvent> {
    let trades = response
        .trades
        .into_iter()
        .map(AccountTrade::try_from)
        .collect::<Result<Vec<_>>>()?;
    if trades.iter().any(|trade| trade.account_id != account_id) {
        anyhow::bail!("Unexpected trade account");
    }
    Ok(TradingEvent::TradesUpdated(TradesUpdated {
        account_id: account_id.into(),
        trades,
    }))
}

pub(super) fn account_updated(
    response: accounts::GetAccountResponse,
    account_id: &str,
) -> Result<TradingEvent> {
    let account = AccountUpdated::try_from(response)?;
    if account.account_id != account_id {
        anyhow::bail!("Unexpected account");
    }
    Ok(TradingEvent::AccountUpdated(account))
}

pub(super) fn timestamp(value: prost_types::Timestamp) -> Result<DateTime<Utc>> {
    let nanos = u32::try_from(value.nanos).context("Invalid timestamp nanos")?;
    DateTime::from_timestamp(value.seconds, nanos).context("Invalid timestamp")
}

impl TryFrom<&ProtoDecimal> for Decimal {
    type Error = anyhow::Error;

    fn try_from(value: &ProtoDecimal) -> Result<Self, Self::Error> {
        Decimal::from_str_exact(&value.value)
            .or_else(|_| Decimal::from_scientific(&value.value))
            .context("Invalid Trade API decimal")
    }
}

impl TryFrom<ProtoDecimal> for Decimal {
    type Error = anyhow::Error;

    fn try_from(value: ProtoDecimal) -> Result<Self, Self::Error> {
        Self::try_from(&value)
    }
}

#[derive(Default)]
pub(super) struct OrderBookState {
    trade_ticker: String,
    asks: BTreeMap<(Decimal, String), Decimal>,
    bids: BTreeMap<(Decimal, String), Decimal>,
    snapshot_received: bool,
    timestamp: Option<DateTime<Utc>>,
}

impl OrderBookState {
    pub(super) fn new(trade_ticker: &str) -> Self {
        Self {
            trade_ticker: trade_ticker.to_owned(),
            ..Self::default()
        }
    }

    pub(super) fn apply(&mut self, update: StreamOrderBook) -> Result<Option<OrderBookUpdated>> {
        if update.symbol != self.trade_ticker {
            anyhow::bail!("Unexpected order book symbol");
        }
        if !update.is_data_snapshot && !self.snapshot_received {
            return Ok(None);
        }
        let before_asks = Self::levels(&self.asks)?;
        let before_bids = Self::levels(&self.bids)?;
        if update.is_data_snapshot {
            self.asks.clear();
            self.bids.clear();
            self.timestamp = None;
            self.snapshot_received = true;
        }
        for row in update.rows {
            let price =
                Decimal::try_from(row.price.as_ref().context("Order book price is missing")?)?;
            let action = Action::try_from(row.action).context("Unknown order book action")?;
            if let Some(value) = row.timestamp {
                let value = timestamp(value)?;
                self.timestamp = Some(self.timestamp.map_or(value, |previous| previous.max(value)));
            }
            let key = (price, row.mpid);
            let (levels, quantity) = match row.side {
                Some(RowSide::SellSize(size)) => (&mut self.asks, Decimal::try_from(&size)?),
                Some(RowSide::BuySize(size)) => (&mut self.bids, Decimal::try_from(&size)?),
                None if action == Action::Remove => {
                    self.asks.remove(&key);
                    self.bids.remove(&key);
                    continue;
                }
                None => anyhow::bail!("Order book side is missing"),
            };
            if quantity < Decimal::ZERO {
                anyhow::bail!("Negative order book quantity");
            }
            if action == Action::Remove || quantity == Decimal::ZERO {
                levels.remove(&key);
            } else {
                levels.insert(key, quantity);
            }
        }
        let asks = Self::changes(
            &before_asks,
            &Self::levels(&self.asks)?,
            update.is_data_snapshot,
        );
        let mut bids = Self::changes(
            &before_bids,
            &Self::levels(&self.bids)?,
            update.is_data_snapshot,
        );
        bids.reverse();
        let now = Utc::now();
        Ok(Some(OrderBookUpdated {
            trade_ticker: update.symbol,
            asks,
            bids,
            is_snapshot: update.is_data_snapshot,
            timestamp: self.timestamp.unwrap_or(now),
            sent_at: now,
        }))
    }

    fn levels(rows: &BTreeMap<(Decimal, String), Decimal>) -> Result<BTreeMap<Decimal, Decimal>> {
        let mut levels: BTreeMap<Decimal, Decimal> = BTreeMap::new();
        for ((price, _), quantity) in rows {
            let total = levels.entry(*price).or_default();
            *total = total
                .checked_add(*quantity)
                .context("Order book quantity overflow")?;
        }
        Ok(levels)
    }

    fn changes(
        before: &BTreeMap<Decimal, Decimal>,
        after: &BTreeMap<Decimal, Decimal>,
        is_snapshot: bool,
    ) -> Vec<OrderBookLevel> {
        let mut levels: Vec<_> = after
            .iter()
            .filter(|(price, quantity)| is_snapshot || before.get(price) != Some(quantity))
            .map(|(price, quantity)| OrderBookLevel {
                price: *price,
                quantity: *quantity,
            })
            .collect();
        if !is_snapshot {
            levels.extend(
                before
                    .keys()
                    .filter(|price| !after.contains_key(price))
                    .map(|price| OrderBookLevel {
                        price: *price,
                        quantity: Decimal::ZERO,
                    }),
            );
            levels.sort_by_key(|level| level.price);
        }
        levels
    }
}

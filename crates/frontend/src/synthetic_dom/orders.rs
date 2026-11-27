//! The cycle's live orders by DOM row. Pure: no GUI, no network.

use std::collections::BTreeMap;

use backend::api::{
    OrderKind, SyntheticOrderStatus, TradeDirection,
    service::results::{Cycle, Group, Order},
};
use rust_decimal::Decimal;
use tracing::warn;
use uuid::Uuid;

use super::book::{BookSide, bucket};
use crate::{
    models::order_side,
    order_form::{self, EditableOrder, Locked},
};

/// One live order on a row.
#[derive(Clone, Debug)]
pub(super) struct RowOrder {
    /// Orders the menu steadily when numbers are missing.
    id: Uuid,
    pub(super) kind: OrderKind,
    pub(super) number: Option<u64>,
    /// Left to fill, in spread lots.
    pub(super) left: Decimal,
    /// What the edit form needs, or why the order cannot change now.
    pub(super) edit: Result<EditableOrder, Locked>,
}

/// A row's orders and what is left to fill on it by kind; zero is none.
#[derive(Clone, Debug, Default)]
pub(super) struct RowOrders {
    entry: Decimal,
    take_profit: Decimal,
    stop_loss: Decimal,
    /// By kind, then number: the menu starts with the kind the cell shows.
    orders: Vec<RowOrder>,
}

impl RowOrders {
    /// The kinds the row holds, in the cycles panel's order.
    pub(super) fn kinds(&self) -> impl Iterator<Item = (OrderKind, Decimal)> + use<> {
        [
            (OrderKind::Open, self.entry),
            (OrderKind::TakeProfit, self.take_profit),
            (OrderKind::StopLoss, self.stop_loss),
        ]
        .into_iter()
        .filter(|(_, lots)| *lots > Decimal::ZERO)
    }

    pub(super) fn orders(&self) -> &[RowOrder] {
        &self.orders
    }

    fn add(&mut self, order: RowOrder) -> Option<()> {
        let sum = match order.kind {
            OrderKind::Open => &mut self.entry,
            OrderKind::TakeProfit => &mut self.take_profit,
            OrderKind::StopLoss => &mut self.stop_loss,
        };
        *sum = sum.checked_add(order.left)?;
        self.orders.push(order);
        Some(())
    }
}

/// Orders that wait or execute, by row price on a grid of `step`. A buy
/// waits among the bids and rounds down, a sell among the asks and rounds
/// up: the row where its level is reached whole. An order the arithmetic
/// cannot place is left out and logged; one order does not take the book down.
pub(super) fn row_orders(cycle: &Cycle, step: Decimal) -> BTreeMap<Decimal, RowOrders> {
    let mut rows = BTreeMap::new();
    for group in cycle.groups.values() {
        let live = group.orders.values().filter(|order| {
            matches!(
                order.status,
                SyntheticOrderStatus::Waiting | SyntheticOrderStatus::Executing
            )
        });
        for order in live {
            if place(&mut rows, cycle, group, order, step).is_none() {
                warn!(order = %order.id, "order left out of the DOM: overflow");
            }
        }
    }
    for row in rows.values_mut() {
        row.orders.sort_by_key(|order| {
            (
                kind_rank(order.kind),
                order.number.is_none(),
                order.number,
                order.id,
            )
        });
    }
    rows
}

fn place(
    rows: &mut BTreeMap<Decimal, RowOrders>,
    cycle: &Cycle,
    group: &Group,
    order: &Order,
    step: Decimal,
) -> Option<()> {
    let left = order.qty.checked_sub(order.filled_qty)?;
    if left.is_zero() {
        return Some(());
    }
    if left < Decimal::ZERO {
        warn!(order = %order.id, "order left out of the DOM: filled beyond its quantity");
        return Some(());
    }
    let side = match order_side(cycle.direction, order.opder_kind) {
        TradeDirection::Buy => BookSide::Bid,
        TradeDirection::Sell => BookSide::Ask,
    };
    let row = bucket(order.price, step, side).ok()?;
    rows.entry(row).or_default().add(RowOrder {
        id: order.id,
        kind: order.opder_kind,
        number: order.number,
        left,
        edit: order_form::editable(cycle, group, order),
    })
}

fn kind_rank(kind: OrderKind) -> u8 {
    match kind {
        OrderKind::Open => 0,
        OrderKind::TakeProfit => 1,
        OrderKind::StopLoss => 2,
    }
}

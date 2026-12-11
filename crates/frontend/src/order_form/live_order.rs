//! A cycle's orders that wait or execute. Pure: no GUI, no network.

use backend::api::{
    OrderKind, SyntheticOrderStatus, TradeDirection,
    service::results::{Cycle, Group, Order},
};
use rust_decimal::Decimal;
use tracing::warn;
use uuid::Uuid;

use super::target::{EditableOrder, Locked, editable};
use crate::models::order_side;

/// An order that waits or executes and has lots left to fill.
#[derive(Clone, PartialEq)]
pub(crate) struct LiveOrder {
    pub(crate) id: Uuid,
    pub(crate) kind: OrderKind,
    pub(crate) number: Option<u64>,
    pub(crate) side: TradeDirection,
    pub(crate) price: Decimal,
    /// Left to fill, in spread lots.
    pub(crate) left: Decimal,
    /// What the edit form and deletion need, or why the order cannot change.
    pub(crate) edit: Result<EditableOrder, Locked>,
    /// The order or its cycle is being deleted: no command until it is gone.
    pub(crate) deleting: bool,
}

/// By kind, then number, orders without a number last. An order the
/// arithmetic cannot place is left out and logged. `deleting` tells, by
/// order id, whether the order or its cycle is being deleted.
pub(crate) fn live_orders(cycle: &Cycle, deleting: impl Fn(Uuid) -> bool) -> Vec<LiveOrder> {
    let mut orders: Vec<LiveOrder> = cycle
        .groups
        .values()
        .flat_map(|group| group.orders.values().map(move |order| (group, order)))
        .filter(|(_, order)| {
            matches!(
                order.status,
                SyntheticOrderStatus::Waiting | SyntheticOrderStatus::Executing
            )
        })
        .filter_map(|(group, order)| live_order(cycle, group, order, deleting(order.id)))
        .collect();
    orders.sort_by_key(|order| {
        (
            kind_rank(order.kind),
            order.number.is_none(),
            order.number,
            order.id,
        )
    });
    orders
}

/// `None` when nothing is left to fill or the arithmetic fails.
fn live_order(cycle: &Cycle, group: &Group, order: &Order, deleting: bool) -> Option<LiveOrder> {
    let Some(left) = order.qty.checked_sub(order.filled_qty) else {
        warn!(order = %order.id, "order left out of live orders: overflow");
        return None;
    };
    if left < Decimal::ZERO {
        warn!(order = %order.id, "order left out of live orders: filled beyond its quantity");
    }
    (left > Decimal::ZERO).then(|| LiveOrder {
        id: order.id,
        kind: order.opder_kind,
        number: order.number,
        side: order_side(cycle.direction, order.opder_kind),
        price: order.price,
        left,
        edit: editable(cycle, group, order),
        deleting,
    })
}

fn kind_rank(kind: OrderKind) -> u8 {
    match kind {
        OrderKind::Open => 0,
        OrderKind::TakeProfit => 1,
        OrderKind::StopLoss => 2,
    }
}

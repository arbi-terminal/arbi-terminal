//! The cycle's live orders at their exact levels. Pure: no GUI, no network.

use std::cmp::Reverse;

use backend::api::service::results::Cycle;
use uuid::Uuid;

use crate::{
    models::cycle_label,
    order_form::{LiveOrder, live_orders},
};

/// The shown cycle's live orders, highest level first.
#[derive(PartialEq)]
pub(super) struct CycleOrders {
    /// As the forms and dialogs name the cycle.
    pub(super) cycle_name: String,
    pub(super) orders: Vec<LiveOrder>,
}

/// On one level as `live_orders` lists them: the sort keeps their order.
/// `deleting` tells, by order id, whether the order or its cycle is being
/// deleted.
pub(super) fn cycle_orders(cycle: &Cycle, deleting: impl Fn(Uuid) -> bool) -> CycleOrders {
    let mut orders = live_orders(cycle, deleting);
    orders.sort_by_key(|order| Reverse(order.price));
    CycleOrders {
        cycle_name: cycle_label(cycle),
        orders,
    }
}

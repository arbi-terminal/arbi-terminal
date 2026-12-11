//! The cycle's live orders by DOM row. Pure: no GUI, no network.

use std::collections::BTreeMap;

use backend::api::TradeDirection;
use rust_decimal::Decimal;
use tracing::warn;

use super::book::{BookSide, bucket};
use crate::order_form::LiveOrder;

/// By row price on a grid of `step`, each row in the order `orders` came. A
/// buy waits among the bids and rounds down, a sell among the asks and
/// rounds up: the row where its level is reached whole. An order the
/// arithmetic cannot place is left out and logged; one order does not take
/// the book down.
pub(super) fn row_orders(orders: Vec<LiveOrder>, step: Decimal) -> BTreeMap<Decimal, Vec<LiveOrder>> {
    let mut rows: BTreeMap<Decimal, Vec<LiveOrder>> = BTreeMap::new();
    for order in orders {
        let side = match order.side {
            TradeDirection::Buy => BookSide::Bid,
            TradeDirection::Sell => BookSide::Ask,
        };
        match bucket(order.price, step, side) {
            Ok(row) => rows.entry(row).or_default().push(order),
            Err(error) => warn!(order = %order.id, ?error, "order left out of the DOM"),
        }
    }
    rows
}

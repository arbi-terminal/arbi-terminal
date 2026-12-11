use backend::api::{
    SyntheticOrderStatus, TradeDirection,
    service::results::{Group, Order},
};
use gpui_kit::{
    component::{
        Sizable as _,
        table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;

use super::{figures::sorted_orders, labels};
use crate::models::order_side;

/// A deleted order stays in its group, faded: what it filled still counts.
const DELETED_OPACITY: f32 = 0.55;

/// What the panel puts in an order's row: its name and its commands.
pub(super) struct OrderControls {
    pub(super) name: AnyElement,
    pub(super) actions: AnyElement,
}

/// A group's orders; `direction` is the cycle's.
pub(super) fn orders_table(
    direction: TradeDirection,
    group: &Group,
    controls: impl Fn(&Order) -> OrderControls,
    cx: &App,
) -> Table {
    let header = TableHeader::new().child(
        TableRow::new()
            .child(TableHead::new().child(t!("CyclesPanel.order").to_string()))
            .child(TableHead::new().child(t!("CyclesPanel.side").to_string()))
            .child(
                TableHead::new()
                    .text_right()
                    .child(t!("CyclesPanel.level").to_string()),
            )
            .child(
                TableHead::new()
                    .text_right()
                    .child(t!("CyclesPanel.volume").to_string()),
            )
            .child(
                TableHead::new()
                    .text_right()
                    .child(t!("CyclesPanel.executed").to_string()),
            )
            .child(
                TableHead::new()
                    .text_right()
                    .child(t!("CyclesPanel.average_price").to_string()),
            )
            .child(
                TableHead::new()
                    .text_right()
                    .child(t!("CyclesPanel.commission").to_string()),
            )
            .child(TableHead::new().child(t!("CyclesPanel.order_status").to_string()))
            .child(TableHead::new()),
    );
    let rows = sorted_orders(group.orders.values())
        .into_iter()
        .map(|order| order_row(direction, order, controls(order), cx));
    Table::new()
        .id(SharedString::from(format!("orders-{}", group.id)))
        .small()
        .child(header)
        .child(TableBody::new().children(rows))
}

fn order_row(
    direction: TradeDirection,
    order: &Order,
    controls: OrderControls,
    cx: &App,
) -> TableRow {
    TableRow::new()
        .when(order.status == SyntheticOrderStatus::Deleted, |row| {
            row.opacity(DELETED_OPACITY)
        })
        .child(TableCell::new().child(controls.name))
        .child(TableCell::new().child(labels::side(order_side(direction, order.opder_kind), cx)))
        .child(
            TableCell::new()
                .text_right()
                .child(labels::number(Some(order.price))),
        )
        .child(
            TableCell::new()
                .text_right()
                .child(labels::number(Some(order.qty))),
        )
        .child(
            TableCell::new()
                .text_right()
                .child(labels::number(Some(order.filled_qty))),
        )
        .child(
            TableCell::new()
                .text_right()
                .child(labels::price(order.avg_fill_spread)),
        )
        .child(
            TableCell::new()
                .text_right()
                .child(labels::money(order.fill_fees)),
        )
        .child(TableCell::new().child(labels::order_status(order.status)))
        .child(TableCell::new().text_right().child(controls.actions))
}

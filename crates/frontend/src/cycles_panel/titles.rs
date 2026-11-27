use backend::api::{
    CycleStatus,
    service::results::{Cycle, Group},
};
use gpui_kit::{
    component::{ActiveTheme as _, h_flex, v_flex},
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;

use super::{figures::Volumes, labels, pnl::Pnl};
use crate::models::cycle_created;

const METRIC_WIDTH: Rems = rems(7.);
/// Fits the cycle status and «Not ready» side by side.
const STATUS_WIDTH: Rems = rems(10.);

/// A cycle's title row: what it trades, its volumes and status. `name` is
/// the cycle's name, made by the panel: clicking it selects the spread.
pub(super) fn cycle_title(cycle: &Cycle, name: impl IntoElement, cx: &App) -> impl IntoElement {
    let name = h_flex()
        .flex_1()
        .min_w_0()
        .gap_2()
        .child(div().min_w_0().overflow_hidden().child(name))
        .child(
            div()
                .flex_none()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(cycle_created(cycle)),
        )
        .child(labels::cycle_direction(cycle.direction, cx).flex_none());
    let status = status_column()
        .child(labels::cycle_status(cycle.status))
        .when(
            cycle.status == CycleStatus::Active && !cycle.is_ready,
            |this| this.child(labels::not_ready()),
        );
    h_flex()
        .w_full()
        .gap_4()
        .child(name)
        .children(metrics(
            Volumes::of_groups(cycle.groups.values()),
            Results {
                closed: Pnl::new(cycle.closed_pnl),
                open: Pnl::new(cycle.open_pnl),
            },
            cx,
        ))
        .child(status)
}

/// Kept in every row, empty in a group's, so the metrics of cycles and
/// groups line up.
fn status_column() -> Div {
    h_flex().flex_none().w(STATUS_WIDTH).gap_1()
}

/// A group's title row: its number, orders and volumes.
pub(super) fn group_title(group: &Group, cx: &App) -> impl IntoElement {
    let name = h_flex()
        .flex_1()
        .min_w_0()
        .gap_2()
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(labels::group_name(group.number)),
        )
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(t!("CyclesPanel.orders_count", count = group.orders.len()).to_string()),
        );
    h_flex()
        .w_full()
        .gap_4()
        .child(name)
        .children(metrics(
            Volumes::of_group(group),
            Results {
                closed: Pnl::new(group.closed_pnl),
                open: Pnl::new(group.open_pnl),
            },
            cx,
        ))
        .child(status_column())
}

/// A cycle's or a group's P&L, as the backend computes it.
struct Results {
    closed: Pnl,
    open: Pnl,
}

/// Volumes, then results: one layout for cycles and groups.
fn metrics(volumes: Option<Volumes>, results: Results, cx: &App) -> [Div; 5] {
    [
        metric(
            t!("CyclesPanel.entry_volume"),
            labels::number(volumes.map(|v| v.entry)),
            cx,
        ),
        metric(
            t!("CyclesPanel.filled"),
            labels::number(volumes.map(|v| v.filled)),
            cx,
        ),
        metric(
            t!("CyclesPanel.open"),
            labels::number(volumes.map(|v| v.open)),
            cx,
        ),
        metric(t!("CyclesPanel.closed_pnl"), results.closed.label(cx), cx),
        metric(t!("CyclesPanel.open_pnl"), results.open.label(cx), cx),
    ]
}

fn metric(label: impl ToString, value: impl IntoElement, cx: &App) -> Div {
    v_flex()
        .flex_none()
        .w(METRIC_WIDTH)
        .items_end()
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(label.to_string()),
        )
        .child(div().child(value))
}

use gpui_kit::{
    component::{ActiveTheme as _, h_flex, tooltip::Tooltip},
    *,
};
use rust_decimal::{Decimal, RoundingStrategy};
use rust_i18n::t;

use super::{
    book::{BookSide, SyntheticBook, format_price},
    synthetic_dom::ORDERS_WIDTH,
};

/// ASK−BID in the row has this many digits past the step's; the tooltip
/// has them all.
const EXTRA_DECIMALS: u32 = 2;

/// The row above the column heads. Its parts stand over the columns: ASK−BID
/// over the volumes, the row step over the prices, nothing over the orders.
pub(super) fn status_row(book: &SyntheticBook, cx: &App) -> Div {
    let step = book.display_step();
    let spread = match book.spread() {
        Some(spread) => rounded(spread, step),
        None => "—".to_owned(),
    };
    let best_prices = best_prices(book);
    let step_text = format_price(step, step);
    let step_label = if book.is_tick_fixed() {
        t!("SyntheticDom.step_fixed", step = step_text.as_str())
    } else {
        t!("SyntheticDom.step", step = step_text.as_str())
    }
    .to_string();
    let step_hint = step_hint(book, &step_text);
    h_flex()
        .flex_none()
        .pl_2()
        .py_1()
        .gap_2()
        .text_xs()
        .text_color(cx.theme().muted_foreground)
        .child(
            div()
                .id("dom-spread")
                .flex_1()
                .min_w_0()
                .truncate()
                .text_right()
                .child(t!("SyntheticDom.ask_bid", spread = spread).to_string())
                .tooltip(move |window, cx| Tooltip::new(best_prices.clone()).build(window, cx)),
        )
        .child(
            div()
                .id("dom-step")
                .flex_1()
                .min_w_0()
                .truncate()
                .text_right()
                .child(step_label)
                .tooltip(move |window, cx| Tooltip::new(step_hint.clone()).build(window, cx)),
        )
        .child(div().flex_none().w(ORDERS_WIDTH))
}

/// Under the ladder, on its columns: Σ under the volumes, AVG under the
/// prices, a hint while nothing is measured; `below` under the orders
/// marks orders past the bottom edge.
pub(super) fn ruler_row(
    book: &SyntheticBook,
    level: Option<(BookSide, Decimal)>,
    below: Option<AnyElement>,
    cx: &App,
) -> Div {
    let row = h_flex()
        .flex_none()
        .pl_2()
        .py_1()
        .gap_2()
        .text_xs()
        .text_color(cx.theme().muted_foreground);
    let orders = h_flex()
        .flex_none()
        .w(ORDERS_WIDTH)
        .pr_1()
        .justify_end()
        .children(below);
    let measured = level.and_then(|(side, price)| Some((side, book.ruler(side, price)?)));
    let Some((side, total)) = measured else {
        return row
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(t!("SyntheticDom.ruler_hint").to_string()),
            )
            .child(orders);
    };
    let lots = total.lots.normalize().to_string();
    let lots = match side {
        BookSide::Ask => t!("SyntheticDom.ruler_buy", lots = lots),
        BookSide::Bid => t!("SyntheticDom.ruler_sell", lots = lots),
    }
    .to_string();
    let average = rounded(total.average, book.display_step());
    row.child(div().flex_1().min_w_0().truncate().text_right().child(lots))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_right()
                .child(t!("SyntheticDom.ruler_avg", price = average).to_string()),
        )
        .child(orders)
}

/// One line per value there is, unrounded.
fn best_prices(book: &SyntheticBook) -> SharedString {
    let text = |price: Decimal| price.normalize().to_string();
    let ask = book.executable_best(BookSide::Ask).map(text);
    let bid = book.executable_best(BookSide::Bid).map(text);
    let mid = book.mid().map(text);
    let spread = book.spread().map(text);
    [
        ask.map(|price| t!("SyntheticDom.best_ask", price = price)),
        bid.map(|price| t!("SyntheticDom.best_bid", price = price)),
        mid.map(|price| t!("SyntheticDom.mid", price = price)),
        spread.map(|spread| t!("SyntheticDom.ask_bid", spread = spread)),
    ]
    .into_iter()
    .flatten()
    .map(|line| line.to_string())
    .collect::<Vec<_>>()
    .join("\n")
    .into()
}

fn step_hint(book: &SyntheticBook, step: &str) -> SharedString {
    let tick = book.base_tick().normalize().to_string();
    let compression = book.compression().to_string();
    if book.is_tick_fixed() {
        t!(
            "SyntheticDom.step_fixed_hint",
            tick = tick,
            compression = compression,
            step = step
        )
    } else {
        t!(
            "SyntheticDom.step_gcd_hint",
            tick = tick,
            compression = compression,
            step = step
        )
    }
    .to_string()
    .into()
}

/// Half away from zero, then padded: `Display` alone cuts digits off.
fn rounded(value: Decimal, step: Decimal) -> String {
    let decimals = step.normalize().scale().saturating_add(EXTRA_DECIMALS);
    let value = value.round_dp_with_strategy(decimals, RoundingStrategy::MidpointAwayFromZero);
    let decimals = decimals as usize;
    format!("{value:.decimals$}")
}

use backend::api::{CycleStatus, SyntheticOrderStatus, TradeDirection};
use gpui_kit::{
    component::{ActiveTheme as _, Sizable as _, tag::Tag},
    *,
};
use rust_decimal::{Decimal, RoundingStrategy};
use rust_i18n::t;

/// `None` when a sum overflowed.
pub(super) fn number(value: Option<Decimal>) -> String {
    value.map_or_else(|| "—".to_owned(), |value| value.normalize().to_string())
}

const MONEY_DECIMALS: u32 = 2;
/// The backend does not round, and the panel has no spread price step.
const PRICE_SIGNIFICANT_DIGITS: u32 = 6;

/// Results and fees: two decimals, never `-0.00`. A dash when the backend
/// has no value.
pub(super) fn money(value: Option<Decimal>) -> String {
    value.map_or_else(
        || "—".to_owned(),
        |value| {
            let rounded = rounded_money(value);
            let decimals = MONEY_DECIMALS as usize;
            format!("{rounded:.decimals$}")
        },
    )
}

/// Zero is never negative.
pub(super) fn rounded_money(value: Decimal) -> Decimal {
    let rounded =
        value.round_dp_with_strategy(MONEY_DECIMALS, RoundingStrategy::MidpointAwayFromZero);
    if rounded.is_zero() {
        Decimal::ZERO
    } else {
        rounded
    }
}

/// An average spread price, padded to its significant digits. A dash before
/// the first fill.
pub(super) fn price(value: Option<Decimal>) -> String {
    value
        .and_then(|value| {
            value.round_sf_with_strategy(
                PRICE_SIGNIFICANT_DIGITS,
                RoundingStrategy::MidpointAwayFromZero,
            )
        })
        .map_or_else(|| "—".to_owned(), |value| value.to_string())
}

/// A dash while the group has no number. The order form keeps its own copy
/// for orders rather than the panel depend on it.
fn ordinal(number: Option<u64>) -> String {
    number.map_or_else(|| "—".to_owned(), |number| number.to_string())
}

pub(super) fn group_name(number: Option<u64>) -> String {
    t!("CyclesPanel.group", number = ordinal(number)).to_string()
}

/// LONG / SHORT.
pub(super) fn cycle_direction_text(direction: TradeDirection) -> String {
    match direction {
        TradeDirection::Buy => t!("CyclesPanel.long"),
        TradeDirection::Sell => t!("CyclesPanel.short"),
    }
    .to_string()
}

pub(super) fn cycle_direction(direction: TradeDirection, cx: &App) -> Div {
    colored(
        cycle_direction_text(direction),
        direction_color(direction, cx),
    )
}

/// BUY / SELL.
pub(super) fn side_text(side: TradeDirection) -> String {
    match side {
        TradeDirection::Buy => t!("CyclesPanel.buy"),
        TradeDirection::Sell => t!("CyclesPanel.sell"),
    }
    .to_string()
}

pub(super) fn side(side: TradeDirection, cx: &App) -> Div {
    colored(side_text(side), direction_color(side, cx))
}

fn direction_color(direction: TradeDirection, cx: &App) -> Hsla {
    match direction {
        TradeDirection::Buy => cx.theme().success,
        TradeDirection::Sell => cx.theme().danger,
    }
}

fn colored(text: impl ToString, color: Hsla) -> Div {
    div()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color)
        .child(text.to_string())
}

pub(super) fn cycle_status(status: CycleStatus) -> Tag {
    let (tag, text) = match status {
        CycleStatus::Active => (Tag::info(), t!("CyclesPanel.cycle_active")),
        CycleStatus::Failed => (Tag::danger(), t!("CyclesPanel.cycle_failed")),
        CycleStatus::Finished => (Tag::success(), t!("CyclesPanel.cycle_finished")),
    };
    tag.small().child(text.to_string())
}

/// An active cycle whose leg books are not all fresh yet.
pub(super) fn not_ready() -> Tag {
    Tag::warning()
        .outline()
        .small()
        .child(t!("CyclesPanel.not_ready").to_string())
}

pub(super) fn order_status(status: SyntheticOrderStatus) -> Tag {
    let (tag, text) = match status {
        SyntheticOrderStatus::Waiting => (Tag::secondary(), t!("CyclesPanel.order_waiting")),
        SyntheticOrderStatus::Executing => (Tag::info(), t!("CyclesPanel.order_executing")),
        SyntheticOrderStatus::Failed => (Tag::danger(), t!("CyclesPanel.order_failed")),
        SyntheticOrderStatus::Finished => (Tag::success(), t!("CyclesPanel.order_finished")),
        SyntheticOrderStatus::Deleted => {
            (Tag::secondary().outline(), t!("CyclesPanel.order_deleted"))
        }
    };
    tag.small().child(text.to_string())
}

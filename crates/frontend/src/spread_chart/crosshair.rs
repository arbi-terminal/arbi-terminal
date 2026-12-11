use std::rc::Rc;

use backend::api::OrderKind;
use gpui_kit::{
    component::{
        IconName, Sizable as _,
        button::Button,
        plot::label::{TEXT_GAP, TEXT_SIZE},
    },
    *,
};
use rust_decimal::Decimal;
use rust_i18n::t;

/// The crosshair's order buttons: TP and SL show while it is hovered.
const ORDER_GROUP: &str = "spread-chart-crosshair-orders";

/// Opens an order of the kind at the level.
pub(super) type OrderAt = Rc<dyn Fn(&(Decimal, OrderKind), &mut Window, &mut App)>;

/// The «+» by the crosshair's value tag: an order at that level.
pub(super) struct CrosshairOrder {
    pub(super) on_click: OrderAt,
    /// Take profit and stop loss beside «+» while the cursor is on it.
    pub(super) exits: bool,
}

/// Inside the area, just left of the value tag and level with it.
pub(super) fn order_button(
    order: &CrosshairOrder,
    level: Decimal,
    label: &str,
    y: Pixels,
    area: Bounds<Pixels>,
    element: Bounds<Pixels>,
) -> Div {
    // No tooltips: one is built once and keeps its level while the button
    // follows the cursor. The value tag beside them shows the level.
    let on_click = order.on_click.clone();
    let entry = Button::new("spread-chart-crosshair-order")
        .xsmall()
        .icon(IconName::Plus)
        .accessibility_label(t!("SpreadChart.order_at_level", level = label).to_string())
        .on_click(move |_, window, cx| on_click(&(level, OrderKind::Open), window, cx));
    // Left of «+», so a quick click on it still opens an entry.
    let exit = |kind: OrderKind, id: &'static str, text: String, name: String| {
        let on_click = order.on_click.clone();
        div()
            .invisible()
            .group_hover(ORDER_GROUP, |style| style.visible())
            .child(
                Button::new(id)
                    .xsmall()
                    .label(text)
                    .accessibility_label(name)
                    .on_click(move |_, window, cx| on_click(&(level, kind), window, cx)),
            )
    };
    let exits = order.exits.then(|| {
        [
            exit(
                OrderKind::StopLoss,
                "spread-chart-crosshair-stop-loss",
                t!("SpreadChart.stop_loss").to_string(),
                t!("SpreadChart.stop_loss_at_level", level = label).to_string(),
            ),
            exit(
                OrderKind::TakeProfit,
                "spread-chart-crosshair-take-profit",
                t!("SpreadChart.take_profit").to_string(),
                t!("SpreadChart.take_profit_at_level", level = label).to_string(),
            ),
        ]
    });
    let half = px(TEXT_SIZE / 2. + TEXT_GAP);
    div()
        .group(ORDER_GROUP)
        .absolute()
        .top(area.top() - element.top() + y - half)
        .right(element.right() - area.right() + px(TEXT_GAP))
        .h(half + half)
        .flex()
        .items_center()
        .gap_1()
        .children(exits.into_iter().flatten())
        .child(entry)
}

use std::rc::Rc;

use backend::api::TradeDirection;
use gpui_kit::{
    component::{
        ActiveTheme as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        dialog::{DialogEntrance, DialogFooter},
        h_flex, v_flex,
    },
    *,
};
use rust_i18n::t;

use super::confirmation::{Leg, Opening};

/// Fits «Purchase» / «Sale» in every language, so the quantities line up.
const SIDE_WIDTH: Rems = rems(5.);

/// Asks about an entry over the form that sends it; cancelling returns to
/// the form as typed. Enter does nothing: the dialog takes it whatever is
/// focused, so an Enter held in a field, or pressed on «Cancel», would send
/// the order. The callbacks tell whether the form still waited for the
/// answer: a second one would close the form underneath.
pub(super) fn confirm_opening<V: 'static>(
    opening: Opening,
    on_confirm: impl Fn(&mut V, &mut Window, &mut Context<V>) -> bool + 'static,
    on_cancel: fn(&mut V, &mut Context<V>) -> bool,
    window: &mut Window,
    cx: &mut Context<V>,
) {
    let form = cx.entity();
    let on_confirm = Rc::new(on_confirm);
    window.open_alert_dialog(cx, move |alert, _, cx| {
        let cancel = {
            let form = form.clone();
            Button::new("order-confirm-cancel")
                .label(t!("OrderForm.cancel").to_string())
                .on_click(move |_, window, cx| {
                    if form.update(cx, on_cancel) {
                        window.close_dialog(cx);
                    }
                })
        };
        let confirm = {
            let (form, on_confirm) = (form.clone(), on_confirm.clone());
            Button::new("order-confirm")
                .primary()
                .label(t!("OrderForm.confirm").to_string())
                .on_click(move |event, window, cx| {
                    // The second click of a double click on the form's button.
                    if event.click_count() > 1 {
                        return;
                    }
                    if form.update(cx, |form, cx| on_confirm(form, window, cx)) {
                        window.close_dialog(cx);
                    }
                })
        };
        let form = form.clone();
        alert
            .centered()
            .entrance(DialogEntrance::Fade)
            .title(t!("OrderForm.confirm_title").to_string())
            .description(opening_description(&opening, cx))
            .footer(DialogFooter::new().child(cancel).child(confirm))
            .on_ok(|_, _, _| false)
            .on_cancel(move |_, _, cx| form.update(cx, on_cancel))
    });
}

fn opening_description(opening: &Opening, cx: &App) -> Div {
    let level = opening.level.normalize().to_string();
    let condition = match opening.direction {
        TradeDirection::Buy => t!("OrderForm.confirm_below", level = level.as_str()),
        TradeDirection::Sell => t!("OrderForm.confirm_above", level = level.as_str()),
    };
    v_flex()
        .gap_3()
        .child(t!("OrderForm.confirm_intro").to_string())
        .child(
            v_flex()
                .gap_1()
                .children(opening.legs.iter().map(|leg| leg_row(leg, cx))),
        )
        .child(condition.to_string())
}

fn leg_row(leg: &Leg, cx: &App) -> Div {
    let (side, color) = match leg.side {
        TradeDirection::Buy => (t!("OrderForm.confirm_buy"), cx.theme().success),
        TradeDirection::Sell => (t!("OrderForm.confirm_sell"), cx.theme().danger),
    };
    h_flex()
        .gap_2()
        .text_color(cx.theme().foreground)
        .child(
            div()
                .w(SIDE_WIDTH)
                .flex_none()
                .text_color(color)
                .child(side.to_string()),
        )
        .child(leg.qty.normalize().to_string())
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(leg.ticker.clone()),
        )
}

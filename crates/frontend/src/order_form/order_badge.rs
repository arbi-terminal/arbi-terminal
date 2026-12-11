//! A level's orders in one badge: one order with its edit and delete
//! buttons; for several, the first order and «+N», which lists them all
//! with their buttons.

use backend::api::{OrderKind, TradeDirection};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        popover::{Popover, PopoverState},
        tag::Tag,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;

use super::{
    delete_dialog::confirm_delete_order,
    live_order::LiveOrder,
    order_form::{locked_text, open_edit, order_name, short_order_name},
};
use crate::{BackendAPI, models::Cycles};

/// «ВХ 12» or «EN 12» in the extra small text, with the tag's padding.
const NAME_WIDTH: Rems = rems(3.);
/// Two digits: more lots than that are not expected.
const LOTS_WIDTH: Rems = rems(1.);
/// Two xsmall icon buttons, or «+N» in their place. No gap before them: the
/// buttons' own padding keeps them off the lots.
const ACTIONS_WIDTH: Rems = rems(2.5);
const GAP: Rems = rems(0.25);
/// Every badge and list row is as wide as any other: name, lots and buttons
/// each keep their width, so the buttons line up.
pub(crate) const BADGE_WIDTH: Rems = rems(NAME_WIDTH.0 + GAP.0 + LOTS_WIDTH.0 + ACTIONS_WIDTH.0);

/// What the buttons need: the form and the dialog call the backend
/// themselves.
#[derive(Clone)]
pub(crate) struct OrderActions {
    pub(crate) backend_api: BackendAPI,
    pub(crate) cycles: Entity<Cycles>,
    /// As the forms and dialogs name the cycle.
    pub(crate) cycle_name: SharedString,
}

/// `more_tooltip` tells where the orders behind «+N» are. `None` for no
/// orders.
pub(crate) fn order_badge(
    orders: &[LiveOrder],
    actions: &OrderActions,
    more_tooltip: SharedString,
    cx: &App,
) -> Option<Div> {
    let (first, rest) = orders.split_first()?;
    Some(if rest.is_empty() {
        order_row(first, actions, None, cx)
    } else {
        let more = h_flex().children(group_list(orders, actions, more_tooltip));
        badge_row(first, more, cx)
    })
}

pub(crate) fn side_color(side: TradeDirection, cx: &App) -> Hsla {
    match side {
        TradeDirection::Buy => cx.theme().success,
        TradeDirection::Sell => cx.theme().danger,
    }
}

/// «+N» opens the orders, each with its buttons; a button closes the list
/// before its form or dialog opens. `None` for no orders.
fn group_list(
    orders: &[LiveOrder],
    actions: &OrderActions,
    tooltip: SharedString,
) -> Option<Popover> {
    let (first, rest) = orders.split_first()?;
    let orders = orders.to_vec();
    let actions = actions.clone();
    let more = Button::new(SharedString::from(format!("order-badge-more-{}", first.id)))
        .ghost()
        .xsmall()
        .label(format!("+{}", rest.len()))
        .accessibility_label(t!("OrderForm.more_orders", count = rest.len()).to_string())
        .tooltip(tooltip);
    let list = Popover::new(SharedString::from(format!("order-badge-list-{}", first.id)))
        .trigger(more)
        .p_0()
        .content(move |_, _, cx| {
            let list = cx.entity();
            let border = cx.theme().border;
            v_flex().children(orders.iter().enumerate().map(|(ix, order)| {
                order_row(order, &actions, Some(list.clone()), cx)
                    .pl_0p5()
                    .py_0p5()
                    .when(ix > 0, |row| row.border_t_1().border_color(border))
            }))
        });
    Some(list)
}

/// The order's label, then edit and delete; both disabled, with the reason
/// in their tooltip, while it cannot change or is being deleted. `list`, if
/// the row sits in one, closes first.
fn order_row(
    order: &LiveOrder,
    actions: &OrderActions,
    list: Option<Entity<PopoverState>>,
    cx: &App,
) -> Div {
    let name = order_name(order.kind, order.number);
    let edit = Button::new(SharedString::from(format!("order-badge-edit-{}", order.id)))
        .ghost()
        .xsmall()
        .icon(IconName::Pencil);
    let delete = Button::new(SharedString::from(format!(
        "order-badge-delete-{}",
        order.id
    )))
    .ghost()
    .xsmall()
    .icon(IconName::Trash);
    let edit_label = t!("OrderForm.edit_order", order = name.as_str()).to_string();
    let delete_label = t!("OrderForm.delete_order", order = name.as_str()).to_string();
    let target = match (order.deleting, order.edit) {
        (true, _) => Err(t!("OrderForm.deleting_order").to_string()),
        (false, Ok(target)) => Ok(target),
        (false, Err(reason)) => Err(locked_text(reason)),
    };
    let (edit, delete) = match target {
        Ok(target) => {
            let close = list.clone();
            let (backend_api, edit_name, edit_cycle) = (
                actions.backend_api.clone(),
                name.clone(),
                actions.cycle_name.clone(),
            );
            let edit = edit.on_click(move |_, window, cx| {
                close_list(close.as_ref(), window, cx);
                open_edit(
                    backend_api.clone(),
                    target,
                    &edit_name,
                    &edit_cycle,
                    window,
                    cx,
                )
            });
            let (cycles, cycle_name) = (actions.cycles.clone(), actions.cycle_name.clone());
            let delete = delete.on_click(move |_, window, cx| {
                close_list(list.as_ref(), window, cx);
                confirm_delete_order(&cycles, target, &name, &cycle_name, window, cx)
            });
            (
                edit.accessibility_label(edit_label),
                delete.accessibility_label(delete_label),
            )
        }
        Err(text) => (
            edit.accessibility_label(edit_label)
                .disabled(true)
                .tooltip(text.clone()),
            delete
                .accessibility_label(delete_label)
                .disabled(true)
                .tooltip(text),
        ),
    };
    badge_row(order, h_flex().child(edit).child(delete), cx)
}

fn close_list(list: Option<&Entity<PopoverState>>, window: &mut Window, cx: &mut App) {
    if let Some(list) = list {
        list.update(cx, |list, cx| list.dismiss(window, cx));
    }
}

/// The order's name, lots left in the side's colour, then `buttons` at the
/// right edge. Regular weight wherever it sits: a bold row around it would
/// widen the name past its tag.
fn badge_row(order: &LiveOrder, buttons: Div, cx: &App) -> Div {
    let lots = div()
        .w(LOTS_WIDTH)
        .flex_none()
        .ml(GAP)
        .truncate()
        .text_xs()
        .text_color(side_color(order.side, cx))
        .child(order.left.normalize().to_string());
    let buttons = buttons.w(ACTIONS_WIDTH).flex_none().justify_end();
    h_flex()
        .font_weight(FontWeight::NORMAL)
        .child(kind_tag(order))
        .child(lots)
        .child(buttons)
}

/// Coloured by kind, not by side: an exit's kind tells its purpose. The
/// xsmall buttons' text and height: the badge reads as one line, and a
/// frame's top and bottom padding match.
fn kind_tag(order: &LiveOrder) -> Tag {
    let tag = match order.kind {
        OrderKind::Open => Tag::info(),
        OrderKind::TakeProfit => Tag::success(),
        OrderKind::StopLoss => Tag::warning(),
    };
    tag.outline()
        .small()
        .text_xs()
        .h_5()
        .w(NAME_WIDTH)
        .flex_none()
        .justify_center()
        .whitespace_nowrap()
        .child(short_order_name(order.kind, order.number))
}

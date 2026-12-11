use std::rc::Rc;

use gpui_kit::{
    component::{
        WindowExt as _,
        button::{Button, ButtonVariants as _},
        dialog::{DialogEntrance, DialogFooter},
        notification::Notification,
    },
    *,
};
use rust_i18n::t;
use uuid::Uuid;

use super::target::{Deletion, EditableOrder, deletion};
use crate::models::Cycles;

/// Asks, then deletes the order; the last entry deletes the cycle, and a
/// case the backend would refuse only gets a notification.
pub(crate) fn confirm_delete_order(
    cycles: &Entity<Cycles>,
    order: EditableOrder,
    order_name: &str,
    cycle_name: &str,
    window: &mut Window,
    cx: &mut App,
) {
    match deletion(&order) {
        Deletion::Order => {
            ask_delete_order(cycles.clone(), order, order_name, cycle_name, window, cx)
        }
        Deletion::Cycle => ask_delete_cycle(
            cycles.clone(),
            order.cycle_id,
            cycle_name,
            t!("OrderForm.last_entry_description").to_string(),
            window,
            cx,
        ),
        Deletion::LastEntryOfGroup => window.push_notification(
            Notification::warning(t!("OrderForm.delete_last_entry_of_group").to_string()),
            cx,
        ),
        Deletion::OverBudget => window.push_notification(
            Notification::warning(t!("OrderForm.delete_order_over_budget").to_string()),
            cx,
        ),
    }
}

/// Asks, then deletes the cycle.
pub(crate) fn confirm_delete_cycle(
    cycles: &Entity<Cycles>,
    cycle_id: Uuid,
    cycle_name: &str,
    window: &mut Window,
    cx: &mut App,
) {
    ask_delete_cycle(
        cycles.clone(),
        cycle_id,
        cycle_name,
        t!("OrderForm.delete_cycle_description").to_string(),
        window,
        cx,
    );
}

/// No undo: a deleted stop loss leaves the position unprotected.
fn ask_delete_order(
    cycles: Entity<Cycles>,
    order: EditableOrder,
    order_name: &str,
    cycle_name: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let title = t!(
        "OrderForm.delete_order_title",
        order = order_name,
        name = cycle_name
    )
    .to_string();
    let (order_name, cycle_name) = (order_name.to_owned(), cycle_name.to_owned());
    open_delete_dialog(
        title,
        t!("OrderForm.delete_order_description").to_string(),
        move |cx| {
            let command = order.delete_command();
            let (order_name, cycle_name) = (order_name.clone(), cycle_name.clone());
            cycles.update(cx, |cycles, cx| {
                cycles.delete_order(command, order_name, cycle_name, cx)
            });
        },
        window,
        cx,
    );
}

/// The cycle cannot be brought back. The dialog does not wait for the
/// backend; the cycles panel shows the progress.
fn ask_delete_cycle(
    cycles: Entity<Cycles>,
    id: Uuid,
    name: &str,
    description: String,
    window: &mut Window,
    cx: &mut App,
) {
    open_delete_dialog(
        t!("OrderForm.delete_cycle_title", name = name).to_string(),
        description,
        move |cx| cycles.update(cx, |cycles, cx| cycles.delete(id, cx)),
        window,
        cx,
    );
}

/// Enter does nothing: the dialog takes it whatever is focused, so an Enter
/// pressed on «Cancel» would delete.
fn open_delete_dialog(
    title: String,
    description: String,
    on_delete: impl Fn(&mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let on_delete = Rc::new(on_delete);
    window.open_alert_dialog(cx, move |alert, _, _| {
        let on_delete = on_delete.clone();
        let cancel = Button::new("delete-dialog-cancel")
            .label(t!("OrderForm.cancel").to_string())
            .on_click(|_, window, cx| window.close_dialog(cx));
        let delete = Button::new("delete-dialog-delete")
            .danger()
            .label(t!("OrderForm.delete").to_string())
            .on_click(move |event, window, cx| {
                // The second click of the double click that opened the dialog.
                if event.click_count() > 1 {
                    return;
                }
                on_delete(cx);
                window.close_dialog(cx);
            });
        // Placed and shown as the order forms are.
        alert
            .centered()
            .entrance(DialogEntrance::Fade)
            .title(title.clone())
            .description(description.clone())
            .footer(DialogFooter::new().child(cancel).child(delete))
            .on_ok(|_, _, _| false)
    });
}

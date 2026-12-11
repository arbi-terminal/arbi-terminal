use backend::api::{
    OrderKind, TradeDirection,
    service::{
        commands::{AddOrders, OrderDescription, UpdateOrder},
        errors::Error as ServiceError,
    },
};
use gpui_kit::{
    component::{
        ActiveTheme as _, Disableable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::InputState,
        menu::{PopupMenu, PopupMenuItem},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_decimal::Decimal;
use rust_i18n::t;

use super::{
    confirm_dialog::confirm_opening,
    confirmation::{Lot, Opening, lots_of_cycle},
    draft::{self, Line, LineErrors},
    fields::{
        Phase, Rejected, add_order_label, direction_label, error_text, field, number_input,
        open_dialog, rejected, rejected_text,
    },
    target::{EditableOrder, ExistingCycle, Locked, Unavailable},
};
use crate::{BackendAPI, confirmations, models::Cycles};

const DIALOG_WIDTH: Rems = rems(26.);

/// Opens the form that adds one order of the kind to the group. A take
/// profit or a stop loss starts with what the entries leave free for it. The
/// confirmations are read first. An entry does not open while its cycle is
/// not in the list (deleted, or the list is loading again): the confirmation
/// would have nothing to tell.
#[expect(clippy::too_many_arguments)]
pub(crate) fn open_order(
    backend_api: BackendAPI,
    cycles: &Entity<Cycles>,
    group: ExistingCycle,
    kind: OrderKind,
    level: Option<Decimal>,
    name: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let title = match kind {
        OrderKind::Open => t!("OrderForm.title_entry", name = name),
        OrderKind::TakeProfit => t!("OrderForm.title_take_profit", name = name),
        OrderKind::StopLoss => t!("OrderForm.title_stop_loss", name = name),
    }
    .to_string();
    let qty = group.totals.free(kind).filter(|qty| *qty > Decimal::ZERO);
    let subject = Subject::New { group, kind };
    let entry_lots = match kind {
        OrderKind::Open => {
            let Some(cycle) = cycles.read(cx).cycle(group.cycle_id) else {
                return;
            };
            Some(lots_of_cycle(cycle))
        }
        OrderKind::TakeProfit | OrderKind::StopLoss => None,
    };
    window
        .spawn(cx, async move |cx| {
            let confirmations = confirmations::load(&backend_api).await;
            // Fails only when the window was closed meanwhile.
            let _ = cx.update(|window, cx| {
                let form = cx.new(|cx| OrderForm {
                    confirm_lots: entry_lots.filter(|_| confirmations.opening_order),
                    ..OrderForm::new(backend_api, subject, level, qty, window, cx)
                });
                show(title, form, window, cx);
            });
        })
        .detach();
}

/// Opens the form that changes an order's level and volume. `order_name`
/// is from [`order_name`].
pub(crate) fn open_edit(
    backend_api: BackendAPI,
    order: EditableOrder,
    order_name: &str,
    cycle_name: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let title = t!(
        "OrderForm.title_edit",
        order = order_name,
        name = cycle_name
    )
    .to_string();
    let subject = Subject::Change(order);
    let form = cx.new(|cx| {
        OrderForm::new(
            backend_api,
            subject,
            Some(order.price),
            Some(order.qty),
            window,
            cx,
        )
    });
    show(title, form, window, cx);
}

/// «Entry», «TP», «SL»: each opens the group's order form of that kind.
/// The entry and the exits start at levels of their own: a level near the
/// market suits an entry, but would fire an exit at once.
pub(crate) fn kind_menu(
    menu: PopupMenu,
    backend_api: &BackendAPI,
    cycles: &Entity<Cycles>,
    group: ExistingCycle,
    entry_level: Option<Decimal>,
    exit_level: Option<Decimal>,
    name: &SharedString,
) -> PopupMenu {
    let item = |kind: OrderKind, level: Option<Decimal>| {
        let (backend_api, cycles, name) = (backend_api.clone(), cycles.clone(), name.clone());
        PopupMenuItem::new(add_order_label(kind)).on_click(move |_, window, cx| {
            open_order(
                backend_api.clone(),
                &cycles,
                group,
                kind,
                level,
                &name,
                window,
                cx,
            )
        })
    };
    menu.item(item(OrderKind::Open, entry_level))
        .item(item(OrderKind::TakeProfit, exit_level))
        .item(item(OrderKind::StopLoss, exit_level))
}

/// A form closed while sending would leave its answer unseen.
fn show(title: String, form: Entity<OrderForm>, window: &mut Window, cx: &mut App) {
    open_dialog(
        title,
        DIALOG_WIDTH,
        form,
        OrderForm::is_busy,
        OrderForm::first_field,
        window,
        cx,
    );
}

/// An order's full name («Вход 1»): everywhere but the badge's tag.
pub(crate) fn order_name(kind: OrderKind, number: Option<u64>) -> String {
    let number = ordinal(number);
    match kind {
        OrderKind::Open => t!("OrderForm.order_open", number = number),
        OrderKind::TakeProfit => t!("OrderForm.order_take_profit", number = number),
        OrderKind::StopLoss => t!("OrderForm.order_stop_loss", number = number),
    }
    .to_string()
}

/// How the order badge names an order: the kind in two letters («ВХ 1»).
pub(super) fn short_order_name(kind: OrderKind, number: Option<u64>) -> String {
    let number = ordinal(number);
    match kind {
        OrderKind::Open => t!("OrderForm.order_open_short", number = number),
        OrderKind::TakeProfit => t!("OrderForm.order_take_profit_short", number = number),
        OrderKind::StopLoss => t!("OrderForm.order_stop_loss_short", number = number),
    }
    .to_string()
}

/// An order's number; a dash while it has none. The cycles panel keeps its
/// own copy for groups rather than depend on the order form.
fn ordinal(number: Option<u64>) -> String {
    number.map_or_else(|| "—".to_owned(), |number| number.to_string())
}

/// Why an order cannot be changed or deleted, as the user reads it.
pub(super) fn locked_text(reason: Locked) -> String {
    match reason {
        Locked::CycleNotActive => t!("OrderForm.cycle_not_active"),
        Locked::Executing => t!("OrderForm.order_executing"),
        Locked::Failed => t!("OrderForm.order_failed"),
        Locked::Finished => t!("OrderForm.order_finished"),
        Locked::Deleted => t!("OrderForm.order_deleted"),
    }
    .to_string()
}

/// Why a spread can take no orders now, as the user reads it.
pub(crate) fn unavailable_text(reason: Unavailable) -> String {
    match reason {
        Unavailable::Creating => t!("OrderForm.creating"),
        Unavailable::CyclesLoading => t!("OrderForm.cycles_loading"),
        Unavailable::CyclesFailed => t!("OrderForm.cycles_failed"),
        Unavailable::Stopped => t!("OrderForm.cycle_stopped"),
        Unavailable::SeveralCycles => t!("OrderForm.several_cycles"),
        Unavailable::NoGroup => t!("OrderForm.no_group"),
    }
    .to_string()
}

fn limit_left_text(left: Decimal) -> String {
    t!("OrderForm.limit_left", left = left.normalize().to_string()).to_string()
}

/// What the form sends.
#[derive(Clone, Copy)]
enum Subject {
    /// A new order of this kind for the group.
    New {
        group: ExistingCycle,
        kind: OrderKind,
    },
    Change(EditableOrder),
}

/// One order's level and volume: a new one for a group, or a waiting one
/// changed. Lives with its dialog: closing it drops what was typed.
struct OrderForm {
    backend_api: BackendAPI,
    /// As when the form opened; the backend judges the rules on sending.
    subject: Subject,
    /// The cycle's lots for the confirmation; `None` sends without asking.
    confirm_lots: Option<Vec<Lot>>,
    level: Entity<InputState>,
    qty: Entity<InputState>,
    /// Problems show from the first try to send on, then follow the typing.
    tried: bool,
    phase: Phase,
    _input_events: [Subscription; 2],
}

impl OrderForm {
    fn new(
        backend_api: BackendAPI,
        subject: Subject,
        level: Option<Decimal>,
        qty: Option<Decimal>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (level, level_events) = number_input(level, Self::changed, Self::submit, window, cx);
        let (qty, qty_events) = number_input(qty, Self::changed, Self::submit, window, cx);
        Self {
            backend_api,
            subject,
            confirm_lots: None,
            level,
            qty,
            tried: false,
            phase: Phase::Editing,
            _input_events: [level_events, qty_events],
        }
    }

    fn is_sending(&self) -> bool {
        self.phase == Phase::Sending
    }

    fn is_busy(&self) -> bool {
        self.phase.is_busy()
    }

    /// A new order's level unless it is filled in already; a changed
    /// order's level, as it is usually moved.
    fn first_field(&self, cx: &App) -> &Entity<InputState> {
        let level_filled = !self.level.read(cx).value().trim().is_empty();
        match self.subject {
            Subject::New { .. } if level_filled => &self.qty,
            Subject::New { .. } | Subject::Change(_) => &self.level,
        }
    }

    fn kind(&self) -> OrderKind {
        match self.subject {
            Subject::New { kind, .. } => kind,
            Subject::Change(order) => order.kind,
        }
    }

    fn check(&self, cx: &App) -> Result<OrderDescription, LineErrors> {
        let level = self.level.read(cx).value();
        let qty = self.qty.read(cx).value();
        draft::check_order(
            Line {
                level: &level,
                qty: &qty,
            },
            self.kind(),
        )
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        if matches!(self.phase, Phase::Failed(_)) {
            self.phase = Phase::Editing;
        }
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Enter reaches here even while the button is loading, and a second
        // click before the confirmation is drawn.
        if self.is_busy() {
            return;
        }
        self.tried = true;
        let Ok(order_description) = self.check(cx) else {
            cx.notify();
            return;
        };
        match self.subject {
            Subject::New { group, .. } => {
                let command = AddOrders {
                    id: group.cycle_id,
                    group_id: group.group_id,
                    order_descriptions: vec![order_description],
                };
                match &self.confirm_lots {
                    Some(lots) => {
                        let opening = Opening::new(group.direction, order_description, lots);
                        self.confirm(opening, command, window, cx);
                    }
                    None => self.add(command, window, cx),
                }
            }
            Subject::Change(order) => {
                let command = UpdateOrder {
                    id: order.cycle_id,
                    group_id: order.group_id,
                    order_id: order.order_id,
                    order_description,
                };
                self.send(
                    async move |backend_api| backend_api.update_order(&command).await,
                    window,
                    cx,
                );
            }
        }
    }

    /// `None` when the volume is too large to tell.
    fn confirm(
        &mut self,
        opening: Option<Opening>,
        command: AddOrders,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match opening {
            Some(opening) => {
                self.phase = Phase::Confirming;
                confirm_opening(
                    opening,
                    move |form, window, cx| form.confirmed(command.clone(), window, cx),
                    Self::confirm_cancelled,
                    window,
                    cx,
                );
            }
            None => self.phase = Phase::Failed(Rejected::QtyTooLarge),
        }
        cx.notify();
    }

    /// Whether the form still waited for the answer.
    fn confirmed(
        &mut self,
        command: AddOrders,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let waited = self.phase == Phase::Confirming;
        if waited {
            self.add(command, window, cx);
        }
        waited
    }

    /// Whether the form still waited for the answer.
    fn confirm_cancelled(&mut self, cx: &mut Context<Self>) -> bool {
        let waited = self.phase == Phase::Confirming;
        if waited {
            self.phase = Phase::Editing;
            cx.notify();
        }
        waited
    }

    fn add(&mut self, command: AddOrders, window: &mut Window, cx: &mut Context<Self>) {
        self.send(
            async move |backend_api| backend_api.add_orders(&command).await,
            window,
            cx,
        );
    }

    /// Detached: a request already sent cannot be taken back. The order
    /// reaches the panel and the DOM as the cycle's next update.
    fn send(
        &mut self,
        call: impl AsyncFnOnce(BackendAPI) -> Result<(), ServiceError> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.phase = Phase::Sending;
        cx.notify();
        let backend_api = self.backend_api.clone();
        cx.spawn_in(window, async move |form, cx| {
            let result = call(backend_api).await;
            // Fails only when the dialog was closed meanwhile: nobody is left to show it to.
            let _ = form.update_in(cx, |form, window, cx| form.sent(result, window, cx));
        })
        .detach();
    }

    /// Success closes the form; a rejection keeps it as typed.
    fn sent(
        &mut self,
        result: Result<(), ServiceError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(()) => window.close_dialog(cx),
            Err(error) => {
                self.phase = Phase::Failed(rejected(&error));
                cx.notify();
            }
        }
    }

    /// The cycle's direction, over a new order only.
    fn direction(&self, cx: &App) -> Option<Div> {
        let Subject::New { group, .. } = self.subject else {
            return None;
        };
        let color = match group.direction {
            TradeDirection::Buy => cx.theme().success,
            TradeDirection::Sell => cx.theme().danger,
        };
        Some(
            div()
                .text_color(color)
                .child(direction_label(group.direction)),
        )
    }

    /// Under the volume: what the limit leaves for an entry, what the
    /// entries leave free for a new exit, what a changed order has filled.
    fn hints(&self) -> Vec<String> {
        match self.subject {
            Subject::New { group, kind } => {
                let hint = match kind {
                    OrderKind::Open => group.limit_left.map(limit_left_text),
                    OrderKind::TakeProfit | OrderKind::StopLoss => {
                        group.totals.free(kind).map(|free| {
                            t!("OrderForm.free", free = free.normalize().to_string()).to_string()
                        })
                    }
                };
                hint.into_iter().collect()
            }
            Subject::Change(order) => {
                let limit = order.limit_left.map(limit_left_text);
                let filled = (order.filled > Decimal::ZERO).then(|| {
                    t!(
                        "OrderForm.filled",
                        filled = order.filled.normalize().to_string()
                    )
                    .to_string()
                });
                limit.into_iter().chain(filled).collect()
            }
        }
    }

    fn failed_text(&self) -> Option<String> {
        let Phase::Failed(reason) = &self.phase else {
            return None;
        };
        let failed = match self.subject {
            Subject::New { .. } => t!("OrderForm.add_failed"),
            Subject::Change(_) => t!("OrderForm.edit_failed"),
        };
        Some(rejected_text(reason, failed.to_string()))
    }

    fn footer(&self, cx: &Context<Self>) -> Div {
        let sending = self.is_sending();
        let submit = match self.subject {
            Subject::New { kind, .. } => add_order_label(kind),
            Subject::Change(_) => t!("OrderForm.save").to_string(),
        };
        h_flex()
            .gap_2()
            .justify_end()
            .child(
                Button::new("order-form-cancel")
                    .label(t!("OrderForm.cancel").to_string())
                    .disabled(sending)
                    .on_click(cx.listener(|form, _, window, cx| {
                        // It would close the confirmation, not yet drawn.
                        if !form.is_busy() {
                            window.close_dialog(cx);
                        }
                    })),
            )
            .child(
                Button::new("order-form-submit")
                    .primary()
                    .label(submit)
                    .loading(sending)
                    .on_click(cx.listener(|form, _, window, cx| form.submit(window, cx))),
            )
    }
}

impl Render for OrderForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let errors = if self.tried {
            self.check(cx).err().unwrap_or_default()
        } else {
            LineErrors::default()
        };
        let sending = self.is_sending();
        let muted = cx.theme().muted_foreground;
        let label = |text: String| div().text_sm().text_color(muted).child(text);
        let hint = |text: String| div().text_xs().text_color(muted).child(text);
        v_flex()
            .gap_3()
            .children(self.direction(cx))
            .child(
                h_flex()
                    .gap_3()
                    .items_start()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(label(t!("OrderForm.level").to_string()))
                            .child(field(&self.level, errors.level, sending, cx)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(label(t!("OrderForm.qty").to_string()))
                            .child(field(&self.qty, errors.qty, sending, cx))
                            .children(self.hints().into_iter().map(hint)),
                    ),
            )
            .when_some(self.failed_text(), |this, text| {
                this.child(error_text(text, cx))
            })
            .child(self.footer(cx))
    }
}

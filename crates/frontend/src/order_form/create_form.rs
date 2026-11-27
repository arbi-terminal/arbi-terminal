use std::rc::Rc;

use backend::api::{
    OrderKind, TradeDirection,
    service::{
        commands::{Create, OrderDescription},
        errors::Error as ServiceError,
    },
    si::results::Spread,
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Sizable as _, Size, StyleSized as _, WindowExt as _,
        button::{Button, ButtonVariants as _, Toggle, ToggleGroup, ToggleVariants as _},
        h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_decimal::Decimal;
use rust_i18n::t;

use super::{
    command::{self, NotTradable},
    confirm_dialog::confirm_opening,
    confirmation::{Opening, lots_of_create},
    draft::{self, Line, LineErrors, NewCycleProblems},
    fields::{
        Phase, Rejected, add_order_label, direction_label, error_text, field, kind_label,
        number_input, open_dialog, rejected, rejected_text,
    },
    limit_picker::{LimitEvent, LimitPicker},
};
use crate::{
    BackendAPI,
    confirmations::{self, Confirmations},
    fees::{self, FeeChanges},
    finam_account,
    limits::{self, Limits},
    models::Cycles,
};

/// Fits the label column beside fields of the usual width.
const DIALOG_WIDTH: Rems = rems(36.5);
/// The column with «Direction», «Entry», «TP», «SL».
const LABEL_WIDTH: Rems = rems(6.5);
/// Kept in every row, with the remove button or empty, so the fields line up.
/// As wide as an xsmall icon button.
const REMOVE_WIDTH: Rems = rems(1.25);
/// In the order of the direction toggles.
const DIRECTIONS: [TradeDirection; 2] = [TradeDirection::Buy, TradeDirection::Sell];

/// Opens the form that starts a cycle of the spread. The saved account is
/// read first, so the form opens knowing it.
pub(crate) fn open_new_cycle(
    backend_api: BackendAPI,
    cycles: Entity<Cycles>,
    spread: Rc<Spread>,
    level: Option<Decimal>,
    direction: Option<TradeDirection>,
    window: &mut Window,
    cx: &mut App,
) {
    let title = t!("OrderForm.title_new", name = spread.name.as_str()).to_string();
    window
        .spawn(cx, async move |cx| {
            let account = finam_account::load_saved(&backend_api).await;
            let fee_changes = fees::load(&backend_api).await;
            let limits = limits::load(&backend_api).await;
            let confirmations = confirmations::load(&backend_api).await;
            // Fails only when the window was closed meanwhile.
            let _ = cx.update(|window, cx| {
                let form = cx.new(|cx| CreateForm {
                    direction,
                    fee_changes,
                    limits,
                    confirmations,
                    ..CreateForm::new(backend_api, cycles, spread, account, level, window, cx)
                });
                // A form closed while sending would let a second create go out.
                open_dialog(
                    title,
                    DIALOG_WIDTH,
                    form,
                    CreateForm::is_busy,
                    CreateForm::first_field,
                    window,
                    cx,
                );
            });
        })
        .detach();
}

/// A take profit or stop loss being typed.
struct ExitRow {
    /// Stable while rows above it come and go.
    id: u64,
    kind: OrderKind,
    level: Entity<InputState>,
    qty: Entity<InputState>,
    _input_events: [Subscription; 2],
}

/// A new cycle's first orders: its entry and any take profits and stop
/// losses. Lives with its dialog: closing it drops what was typed.
struct CreateForm {
    backend_api: BackendAPI,
    /// Told of the cycle on its way: the spread takes no second one meanwhile.
    cycles: Entity<Cycles>,
    spread: Rc<Spread>,
    /// From the settings; `None` when none is chosen.
    account: Option<String>,
    /// From the settings, over the defaults.
    fee_changes: FeeChanges,
    /// From the settings: the spread's limit goes into the cycle, a new one
    /// is saved back.
    limits: Limits,
    /// From the settings.
    confirmations: Confirmations,
    is_limit_open: bool,
    /// Typed text counts on save only; opening the picker shows the limit.
    limit_input: Entity<InputState>,
    is_limit_invalid: bool,
    not_tradable: Option<NotTradable>,
    direction: Option<TradeDirection>,
    entry_level: Entity<InputState>,
    entry_qty: Entity<InputState>,
    exits: Vec<ExitRow>,
    next_exit_id: u64,
    /// Problems show from the first try to send on, then follow the typing.
    tried: bool,
    phase: Phase,
    _input_events: [Subscription; 3],
}

impl CreateForm {
    fn new(
        backend_api: BackendAPI,
        cycles: Entity<Cycles>,
        spread: Rc<Spread>,
        account: Option<String>,
        level: Option<Decimal>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (entry_level, level_events) =
            number_input(level, Self::changed, Self::submit, window, cx);
        let (entry_qty, qty_events) = number_input(None, Self::changed, Self::submit, window, cx);
        let limit_input = cx.new(|cx| InputState::new(window, cx));
        let limit_events = cx.subscribe_in(
            &limit_input,
            window,
            |form, _, event: &InputEvent, _, cx| match event {
                InputEvent::Change => {
                    form.is_limit_invalid = false;
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => form.save_limit(cx),
                InputEvent::Focus | InputEvent::Blur => {}
            },
        );
        Self {
            backend_api,
            cycles,
            not_tradable: command::tradable(&spread).err(),
            spread,
            account,
            fee_changes: FeeChanges::default(),
            limits: Limits::default(),
            confirmations: Confirmations::default(),
            is_limit_open: false,
            limit_input,
            is_limit_invalid: false,
            direction: None,
            entry_level,
            entry_qty,
            exits: Vec::new(),
            next_exit_id: 0,
            tried: false,
            phase: Phase::Editing,
            _input_events: [level_events, qty_events, limit_events],
        }
    }

    fn limit(&self) -> u32 {
        self.limits.limit(self.spread.id)
    }

    fn limit_event(&mut self, event: &LimitEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            LimitEvent::OpenChanged(open) => {
                self.is_limit_open = *open;
                if *open {
                    let text = self.limit().to_string();
                    self.is_limit_invalid = false;
                    self.limit_input.update(cx, |input, cx| {
                        input.set_value(text, window, cx);
                        // Typing replaces the limit at once.
                        input.select_all(window, cx);
                    });
                }
                cx.notify();
            }
            LimitEvent::Save => self.save_limit(cx),
        }
    }

    /// The spread's limit from now on, for this cycle and the next ones.
    fn save_limit(&mut self, cx: &mut Context<Self>) {
        let Some(limit) = limits::parse(&self.limit_input.read(cx).value()) else {
            self.is_limit_invalid = true;
            cx.notify();
            return;
        };
        self.limits.set(self.spread.id, &self.spread.name, limit);
        self.is_limit_open = false;
        let backend_api = self.backend_api.clone();
        let limits = self.limits.clone();
        cx.spawn(async move |_, _| limits::save(&backend_api, &limits).await)
            .detach();
        self.changed(cx);
    }

    fn is_sending(&self) -> bool {
        self.phase == Phase::Sending
    }

    fn is_busy(&self) -> bool {
        self.phase.is_busy()
    }

    /// The spread can be traded and there is an account to trade it on.
    fn can_send(&self) -> bool {
        self.not_tradable.is_none() && self.account.is_some()
    }

    /// Nothing to type or press: the form is sending, or never can.
    fn is_locked(&self) -> bool {
        self.is_sending() || !self.can_send()
    }

    /// The entry's level, unless it is filled in already.
    fn first_field(&self, cx: &App) -> &Entity<InputState> {
        if self.entry_level.read(cx).value().trim().is_empty() {
            &self.entry_level
        } else {
            &self.entry_qty
        }
    }

    fn typed_exits(&self, cx: &App) -> Vec<(OrderKind, SharedString, SharedString)> {
        self.exits
            .iter()
            .map(|row| {
                (
                    row.kind,
                    row.level.read(cx).value(),
                    row.qty.read(cx).value(),
                )
            })
            .collect()
    }

    fn check(&self, cx: &App) -> Result<Vec<OrderDescription>, NewCycleProblems> {
        let level = self.entry_level.read(cx).value();
        let qty = self.entry_qty.read(cx).value();
        let typed_exits = self.typed_exits(cx);
        draft::check_new_cycle(
            Line {
                level: &level,
                qty: &qty,
            },
            &lines(&typed_exits),
        )
    }

    fn set_direction(&mut self, direction: Option<TradeDirection>, cx: &mut Context<Self>) {
        self.direction = direction;
        self.changed(cx);
    }

    fn add_exit(&mut self, kind: OrderKind, window: &mut Window, cx: &mut Context<Self>) {
        let entry_qty = self.entry_qty.read(cx).value();
        let typed_exits = self.typed_exits(cx);
        let start_qty = draft::exit_start_qty(kind, &entry_qty, &lines(&typed_exits));
        let (level, level_events) = number_input(None, Self::changed, Self::submit, window, cx);
        let (qty, qty_events) = number_input(start_qty, Self::changed, Self::submit, window, cx);
        self.exits.push(ExitRow {
            id: self.next_exit_id,
            kind,
            level,
            qty,
            _input_events: [level_events, qty_events],
        });
        self.next_exit_id += 1;
        self.changed(cx);
    }

    fn remove_exit(&mut self, id: u64, cx: &mut Context<Self>) {
        self.exits.retain(|row| row.id != id);
        self.changed(cx);
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        if matches!(self.phase, Phase::Failed(_)) {
            self.phase = Phase::Editing;
        }
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Enter reaches here even while the button is disabled, and a second
        // click before the confirmation is drawn.
        if self.is_busy() || !self.can_send() {
            return;
        }
        self.tried = true;
        let (Ok(orders), Some(direction), Some(account_id)) =
            (self.check(cx), self.direction, &self.account)
        else {
            cx.notify();
            return;
        };
        let command = match command::create(
            &self.spread,
            account_id,
            direction,
            orders,
            &self.fee_changes,
            self.limit(),
        ) {
            Ok(command) => command,
            Err(reason) => {
                self.not_tradable = Some(reason);
                cx.notify();
                return;
            }
        };
        if self.confirmations.opening_order {
            self.confirm(command, window, cx);
        } else {
            self.send(command, window, cx);
        }
    }

    fn confirm(&mut self, command: Create, window: &mut Window, cx: &mut Context<Self>) {
        let opening = command
            .order_descriptions
            .iter()
            .find(|order| order.opder_kind == OrderKind::Open)
            .and_then(|order| Opening::new(command.direction, *order, &lots_of_create(&command)));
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
    fn confirmed(&mut self, command: Create, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let waited = self.phase == Phase::Confirming;
        if waited {
            self.send(command, window, cx);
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

    fn send(&mut self, command: Create, window: &mut Window, cx: &mut Context<Self>) {
        let (id, spread_id) = (command.id, command.spread_id);
        self.cycles
            .update(cx, |cycles, cx| cycles.creating(id, spread_id, cx));
        self.phase = Phase::Sending;
        cx.notify();
        let backend_api = self.backend_api.clone();
        let cycles = self.cycles.clone();
        // Detached: a request already sent cannot be taken back, and a new
        // cycle must reach the list even if the dialog is closed meanwhile.
        cx.spawn_in(window, async move |form, cx| {
            let result = backend_api.create_cycle(&command).await;
            cycles.update(cx, |cycles, cx| match result {
                Ok(()) => cycles.created(id, cx),
                Err(_) => cycles.create_failed(id, cx),
            });
            // Fails only when the dialog was closed meanwhile: nobody is left to show it to.
            let _ = form.update_in(cx, |form, window, cx| form.sent(result, window, cx));
        })
        .detach();
    }

    /// Success closes the form: the cycle shows in the cycles panel. A
    /// rejection keeps it as typed.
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

    /// The chosen one filled with the buy or sell colour; clicking it again
    /// leaves none chosen.
    fn direction_row(&self, cx: &Context<Self>) -> Div {
        let toggle = |direction: TradeDirection| {
            let (id, background, foreground) = match direction {
                TradeDirection::Buy => (
                    "order-form-long",
                    cx.theme().success,
                    cx.theme().success_foreground,
                ),
                TradeDirection::Sell => (
                    "order-form-short",
                    cx.theme().danger,
                    cx.theme().danger_foreground,
                ),
            };
            let checked = self.direction == Some(direction);
            // A small toggle pads less than a small button of the same height.
            Toggle::new(id)
                .px_2()
                .label(direction_label(direction))
                .checked(checked)
                .when(checked, |this| {
                    this.bg(background)
                        .border_color(background)
                        .text_color(foreground)
                })
        };
        let missing = self.tried && self.direction.is_none();
        h_flex()
            .gap_3()
            .child(row_label(t!("OrderForm.direction").to_string(), cx))
            .child(
                ToggleGroup::new("order-form-direction")
                    .single()
                    .segmented()
                    .outline()
                    .small()
                    .disabled(self.is_locked())
                    .children(DIRECTIONS.map(toggle))
                    .on_click(cx.listener(|form, checked: &Vec<bool>, _, cx| {
                        let chosen = checked.iter().position(|checked| *checked);
                        let direction = chosen.and_then(|ix| DIRECTIONS.get(ix));
                        form.set_direction(direction.copied(), cx)
                    })),
            )
            .when(missing, |this| {
                this.child(error_text(t!("OrderForm.choose_direction").to_string(), cx))
            })
    }

    fn header_row(cx: &Context<Self>) -> Div {
        h_flex()
            .gap_3()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child(div().w(LABEL_WIDTH).flex_none())
            .child(div().flex_1().child(t!("OrderForm.level").to_string()))
            .child(div().flex_1().child(t!("OrderForm.qty").to_string()))
            .child(div().w(REMOVE_WIDTH).flex_none())
    }

    fn limit_row(&self, locked: bool, cx: &Context<Self>) -> Div {
        let picker = LimitPicker {
            limit: self.limit(),
            is_open: self.is_limit_open,
            invalid: self.is_limit_invalid,
            disabled: locked,
            input: self.limit_input.clone(),
            on_event: Rc::new(cx.listener(|form, event: &LimitEvent, window, cx| {
                form.limit_event(event, window, cx)
            })),
        };
        h_flex()
            .gap_3()
            .child(div().w(LABEL_WIDTH).flex_none())
            .child(div().flex_1())
            .child(div().flex_1().child(picker))
            .child(div().w(REMOVE_WIDTH).flex_none())
    }

    fn exit_buttons(&self, cx: &Context<Self>) -> Div {
        let button = |kind: OrderKind, id: &'static str| {
            Button::new(id)
                .ghost()
                .small()
                .icon(IconName::Plus)
                .label(kind_label(kind))
                .accessibility_label(add_order_label(kind))
                .tooltip(add_order_label(kind))
                .disabled(self.is_locked())
                .on_click(cx.listener(move |form, _, window, cx| form.add_exit(kind, window, cx)))
        };
        h_flex()
            .gap_2()
            .pl(LABEL_WIDTH)
            .child(button(OrderKind::TakeProfit, "order-form-add-take-profit"))
            .child(button(OrderKind::StopLoss, "order-form-add-stop-loss"))
    }

    fn footer(&self, cx: &Context<Self>) -> Div {
        let sending = self.is_sending();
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
                    .label(t!("OrderForm.create").to_string())
                    .loading(sending)
                    .disabled(!self.can_send())
                    .on_click(cx.listener(|form, _, window, cx| form.submit(window, cx))),
            )
    }
}

impl Render for CreateForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let problems = if self.tried {
            self.check(cx).err()
        } else {
            None
        };
        let entry_errors = problems.as_ref().map(|p| p.entry).unwrap_or_default();
        let exit_errors = |ix: usize| {
            problems
                .as_ref()
                .and_then(|p| p.exits.get(ix).copied())
                .unwrap_or_default()
        };
        let locked = self.is_locked();
        let failed = match &self.phase {
            Phase::Failed(reason) => Some(rejected_text(
                reason,
                t!("OrderForm.create_failed").to_string(),
            )),
            Phase::Editing | Phase::Confirming | Phase::Sending => None,
        };
        v_flex()
            .gap_3()
            .when_some(self.not_tradable.as_ref(), |this, reason| {
                this.child(error_text(not_tradable_text(reason), cx))
            })
            .when(self.account.is_none(), |this| {
                let section = t!("Settings.api_settings");
                let text = t!("OrderForm.no_account", section = section.as_ref());
                this.child(error_text(text.to_string(), cx))
            })
            .child(self.direction_row(cx))
            .child(Self::header_row(cx))
            .child(order_row(
                kind_label(OrderKind::Open),
                &self.entry_level,
                &self.entry_qty,
                entry_errors,
                None,
                locked,
                cx,
            ))
            .child(self.limit_row(locked, cx))
            .children(self.exits.iter().enumerate().map(|(ix, row)| {
                let id = row.id;
                let remove = Button::new(SharedString::from(format!("order-form-remove-{id}")))
                    .ghost()
                    .xsmall()
                    .icon(IconName::Trash)
                    .accessibility_label(t!("OrderForm.remove").to_string())
                    .tooltip(t!("OrderForm.remove").to_string())
                    .disabled(locked)
                    .on_click(cx.listener(move |form, _, _, cx| form.remove_exit(id, cx)));
                order_row(
                    kind_label(row.kind),
                    &row.level,
                    &row.qty,
                    exit_errors(ix),
                    Some(remove),
                    locked,
                    cx,
                )
            }))
            .child(self.exit_buttons(cx))
            .when_some(failed, |this, text| this.child(error_text(text, cx)))
            .child(self.footer(cx))
    }
}

fn order_row(
    kind: String,
    level: &Entity<InputState>,
    qty: &Entity<InputState>,
    errors: LineErrors,
    remove: Option<Button>,
    disabled: bool,
    cx: &App,
) -> Div {
    h_flex()
        .gap_3()
        .items_start()
        .child(row_label(kind, cx))
        .child(field(level, errors.level, disabled, cx))
        .child(field(qty, errors.qty, disabled, cx))
        .child(
            h_flex()
                .w(REMOVE_WIDTH)
                .flex_none()
                .input_h(Size::Small)
                .justify_end()
                .children(remove),
        )
}

/// «Direction», «Entry», «TP», «SL»: centred on the line of the small
/// controls beside them.
fn row_label(text: String, cx: &App) -> Div {
    h_flex()
        .w(LABEL_WIDTH)
        .flex_none()
        .input_h(Size::Small)
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .whitespace_nowrap()
        .child(text)
}

fn lines(typed: &[(OrderKind, SharedString, SharedString)]) -> Vec<(OrderKind, Line<'_>)> {
    typed
        .iter()
        .map(|(kind, level, qty)| (*kind, Line { level, qty }))
        .collect()
}

fn not_tradable_text(reason: &NotTradable) -> String {
    match reason {
        NotTradable::NoTradingSignalFormula => t!("OrderForm.no_trading_signal_formula"),
        NotTradable::NoTradingSteps { ticker } => {
            t!("OrderForm.no_trading_steps", ticker = ticker.as_str())
        }
        NotTradable::NoTradeTicker { ticker } => {
            t!("OrderForm.no_trade_ticker", ticker = ticker.as_str())
        }
        NotTradable::InvalidLot { ticker } => t!("OrderForm.invalid_lot", ticker = ticker.as_str()),
        NotTradable::NoTradingAssets => t!("OrderForm.no_trading_assets"),
    }
    .to_string()
}

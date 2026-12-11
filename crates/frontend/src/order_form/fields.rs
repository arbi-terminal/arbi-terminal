use std::cell::Cell;

use backend::api::{OrderKind, TradeDirection, service::errors::Error as ServiceError};
use gpui_kit::{
    component::{
        ActiveTheme as _, Sizable as _, WindowExt as _,
        dialog::DialogEntrance,
        input::{Input, InputEvent, InputState},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_decimal::Decimal;
use rust_i18n::t;

use super::draft::FieldError;

/// Where a form is with its command.
#[derive(PartialEq)]
pub(super) enum Phase {
    Editing,
    /// The confirmation is open over the form.
    Confirming,
    Sending,
    /// The form keeps what was typed.
    Failed(Rejected),
}

impl Phase {
    /// The form must not close or send again.
    pub(super) fn is_busy(&self) -> bool {
        match self {
            Self::Confirming | Self::Sending => true,
            Self::Editing | Self::Failed(_) => false,
        }
    }
}

/// Why a command was not accepted, as the form tells it. The
/// backend holds every rule; the form only reads the fields.
#[derive(PartialEq)]
pub(super) enum Rejected {
    /// Take profits or stop losses would exceed the entries.
    OverEntry,
    /// The cycle's entries would exceed its limit.
    OpeningQtyLimit,
    /// A changed order's volume must exceed what it has filled.
    NotAboveFilled,
    CycleNotActive,
    /// The order is executing or done.
    OrderNotWaiting,
    /// The cycle, the group or the order is no longer there.
    Gone,
    /// An asset of the spread is traded by another cycle.
    AssetInUse,
    /// An asset of the spread is not trading now.
    AssetNotActive,
    /// The backend cannot parse the spread's trading signal formula.
    InvalidFormula,
    /// No session with Finam: the key is missing, refused or still checked.
    NotAuthenticated,
    /// Found by the form before sending: an asset's quantity is beyond `Decimal`.
    QtyTooLarge,
    /// A failure on the way, or a rule the forms never break: the form's
    /// own «couldn't …, try again».
    Other,
}

/// Every variant is listed: a new one stops the build until the forms
/// decide what to say about it.
pub(super) fn rejected(error: &ServiceError) -> Rejected {
    match error {
        ServiceError::InvalidGroupQuantity { .. } => Rejected::OverEntry,
        ServiceError::OpeningQtyLimitExceeded { .. } => Rejected::OpeningQtyLimit,
        ServiceError::InvalidOrderQuantity { .. } => Rejected::NotAboveFilled,
        ServiceError::InvalidCycleStatus { .. } => Rejected::CycleNotActive,
        ServiceError::InvalidOrderStatus { .. } => Rejected::OrderNotWaiting,
        ServiceError::CycleNotFound
        | ServiceError::GroupNotFound { .. }
        | ServiceError::OrderNotFound { .. } => Rejected::Gone,
        ServiceError::AssetAlreadyInUse => Rejected::AssetInUse,
        ServiceError::AssetNotActive { .. } => Rejected::AssetNotActive,
        ServiceError::InvalidFormula { .. } => Rejected::InvalidFormula,
        ServiceError::TradeAPINotAuthenticated => Rejected::NotAuthenticated,
        ServiceError::Internal { .. } => Rejected::Other,
        // Checked before sending: the spread is not tradable without them.
        ServiceError::NoPositiveSyntheticLot { .. }
        | ServiceError::InvalidSyntheticLotSize { .. }
        // A fresh id goes with every create; a changed order keeps its kind.
        | ServiceError::CycleAlreadyExists
        | ServiceError::OrderKindMismatch { .. }
        // From the cycle's execution, never from a form's command.
        | ServiceError::AssetNotFound { .. }
        | ServiceError::NoExecutingLot { .. }
        | ServiceError::LegNotFound { .. }
        | ServiceError::InvalidLegStatus { .. }
        | ServiceError::OrderIdMismatch { .. }
        | ServiceError::TradeAlreadyAccounted { .. } => Rejected::Other,
    }
}

/// `failed` is the form's own «couldn't …, try again» for `Rejected::Other`.
pub(super) fn rejected_text(rejected: &Rejected, failed: String) -> String {
    match rejected {
        Rejected::OverEntry => t!("OrderForm.rejected_over_entry"),
        Rejected::OpeningQtyLimit => t!("OrderForm.rejected_opening_qty_limit"),
        Rejected::NotAboveFilled => t!("OrderForm.rejected_not_above_filled"),
        Rejected::CycleNotActive => t!("OrderForm.rejected_cycle_not_active"),
        Rejected::OrderNotWaiting => t!("OrderForm.rejected_order_not_waiting"),
        Rejected::Gone => t!("OrderForm.rejected_gone"),
        Rejected::AssetInUse => t!("OrderForm.rejected_asset_in_use"),
        Rejected::AssetNotActive => t!("OrderForm.rejected_asset_not_active"),
        Rejected::InvalidFormula => t!("OrderForm.rejected_invalid_formula"),
        Rejected::NotAuthenticated => t!("OrderForm.rejected_not_authenticated"),
        Rejected::QtyTooLarge => t!("OrderForm.qty_too_large"),
        Rejected::Other => return failed,
    }
    .to_string()
}

/// Opens a form in a dialog. Enter belongs to the form: an input passes it
/// on, and the dialog would close before the answer. While the form is busy,
/// Esc, the backdrop and × do nothing. Typing starts in
/// `first_field`, set once per opening.
pub(super) fn open_dialog<V: Render>(
    title: String,
    width: Rems,
    form: Entity<V>,
    is_busy: fn(&V) -> bool,
    first_field: for<'a> fn(&'a V, &App) -> &'a Entity<InputState>,
    window: &mut Window,
    cx: &mut App,
) {
    // A second click before the first form opened would stack another one,
    // and either form's success closes the top dialog.
    if window.has_active_dialog(cx) {
        return;
    }
    let initial_focus = Cell::new(true);
    window.open_dialog(cx, move |dialog, window, cx| {
        if initial_focus.replace(false) {
            first_field(form.read(cx), cx)
                .focus_handle(cx)
                .focus(window, cx);
        }
        let busy_form = form.clone();
        dialog
            .title(title.clone())
            .w(width.to_pixels(window.rem_size()))
            .centered()
            .entrance(DialogEntrance::Fade)
            .on_ok(|_, _, _| false)
            .on_cancel(move |_, _, cx| !is_busy(busy_form.read(cx)))
            // The title stands further off than the form's rows from each other.
            .child(div().pt_2().child(form.clone()))
    });
}

/// A number field whose changes and Enter go to the form that owns it.
pub(super) fn number_input<V: 'static>(
    value: Option<Decimal>,
    on_change: fn(&mut V, &mut Context<V>),
    on_enter: fn(&mut V, &mut Window, &mut Context<V>),
    window: &mut Window,
    cx: &mut Context<V>,
) -> (Entity<InputState>, Subscription) {
    let input = cx.new(|cx| {
        let state = InputState::new(window, cx);
        match value {
            Some(value) => state.default_value(value.normalize().to_string()),
            None => state,
        }
    });
    let events = cx.subscribe_in(
        &input,
        window,
        move |form, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => on_change(form, cx),
            InputEvent::PressEnter { .. } => on_enter(form, window, cx),
            InputEvent::Focus | InputEvent::Blur => {}
        },
    );
    (input, events)
}

/// The input with its problem right under it.
pub(super) fn field(
    input: &Entity<InputState>,
    error: Option<FieldError>,
    disabled: bool,
    cx: &App,
) -> Div {
    v_flex()
        .flex_1()
        .min_w_0()
        .gap_1()
        .child(Input::new(input).small().disabled(disabled))
        .when_some(error, |this, error| {
            this.child(error_text(field_error_text(error), cx))
        })
}

pub(super) fn error_text(text: String, cx: &App) -> Div {
    div().text_sm().text_color(cx.theme().danger).child(text)
}

fn field_error_text(error: FieldError) -> String {
    match error {
        FieldError::Required => t!("OrderForm.required"),
        FieldError::NotANumber => t!("OrderForm.not_a_number"),
        FieldError::NotPositive => t!("OrderForm.not_positive"),
    }
    .to_string()
}

/// The cycle's direction: LONG buys the spread to enter, SHORT sells it.
pub(super) fn direction_label(direction: TradeDirection) -> String {
    match direction {
        TradeDirection::Buy => t!("OrderForm.long"),
        TradeDirection::Sell => t!("OrderForm.short"),
    }
    .to_string()
}

/// «Add an entry / a TP / an SL»: the menus, the submit button, the create
/// form's «+ TP» and «+ SL».
pub(super) fn add_order_label(kind: OrderKind) -> String {
    match kind {
        OrderKind::Open => t!("OrderForm.add_entry"),
        OrderKind::TakeProfit => t!("OrderForm.add_take_profit"),
        OrderKind::StopLoss => t!("OrderForm.add_stop_loss"),
    }
    .to_string()
}

pub(super) fn kind_label(kind: OrderKind) -> String {
    match kind {
        OrderKind::Open => t!("OrderForm.entry"),
        OrderKind::TakeProfit => t!("OrderForm.take_profit"),
        OrderKind::StopLoss => t!("OrderForm.stop_loss"),
    }
    .to_string()
}

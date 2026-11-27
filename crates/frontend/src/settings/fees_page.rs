use std::{collections::BTreeMap, time::Duration};

use gpui_kit::{
    component::{
        ActiveTheme as _, Disableable as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        input::{Input, InputEvent, InputState},
        scroll::ScrollableElement as _,
        setting::{SettingGroup, SettingItem, SettingPage},
        table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_decimal::{Decimal, RoundingStrategy};
use rust_i18n::t;

use crate::{
    BackendAPI,
    fees::{self, FeeChanges, FeeField, FeeRow, Fees},
};

const SAVE_DELAY: Duration = Duration::from_millis(300);
/// How many decimals a fee field accepts and shows. A rate there is a percent
/// (0.004620), though it is stored as a fraction (0.0000462).
const RATE_DECIMALS: u32 = 6;
const FIX_DECIMALS: u32 = 3;
const EXCHANGE_WIDTH: Rems = rems(5.);
const ASSET_TYPE_WIDTH: Rems = rems(9.);
const FEE_TYPE_WIDTH: Rems = rems(8.);
const FIELD_WIDTH: Rems = rems(7.25);
const RESET_WIDTH: Rems = rems(2.5);
/// Wider than the dialog, so the table scrolls.
const TABLE_WIDTH: Rems = rems(
    EXCHANGE_WIDTH.0
        + ASSET_TYPE_WIDTH.0
        + FEE_TYPE_WIDTH.0
        + FIELD_WIDTH.0 * FeeField::ALL.len() as f32
        + RESET_WIDTH.0,
);

#[derive(Clone, Copy)]
enum FieldError {
    NotANumber,
    Negative,
    TooManyDecimals,
}

pub(super) struct FeesPage {
    table: Entity<FeeTable>,
}

impl FeesPage {
    pub(super) fn new(backend_api: BackendAPI, window: &mut Window, cx: &mut App) -> Self {
        Self {
            table: cx.new(|cx| FeeTable::new(backend_api, window, cx)),
        }
    }

    pub(super) fn page(&self) -> SettingPage {
        let table = self.table.clone();
        SettingPage::new(t!("Settings.fees").to_string())
            .group(SettingGroup::new().item(SettingItem::render(move |_, _, _| table.clone())))
    }
}

type RowInputs = [Entity<InputState>; FeeField::ALL.len()];

/// The fee table with the user's changes. Fields stay off until the saved
/// changes are read, so typing cannot be overwritten by them.
struct FeeTable {
    backend_api: BackendAPI,
    /// `None` while reading.
    changes: Option<FeeChanges>,
    inputs: BTreeMap<FeeRow, RowInputs>,
    /// Shown under the table, in its order.
    errors: BTreeMap<(FeeRow, FeeField), FieldError>,
    /// Waits out `SAVE_DELAY`; a newer change replaces it.
    save: Option<Task<()>>,
    _load: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl FeeTable {
    fn new(backend_api: BackendAPI, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut inputs = BTreeMap::new();
        let mut subscriptions = Vec::new();
        for row in FeeRow::ALL {
            let fees = row.default_fees();
            let row_inputs = FeeField::ALL.map(|field| {
                let input = cx.new(|cx| {
                    InputState::new(window, cx).default_value(shown(fees.get(field), field))
                });
                subscriptions.push(cx.subscribe_in(
                    &input,
                    window,
                    move |this, input, event: &InputEvent, _, cx| {
                        if let InputEvent::Change = event {
                            this.edited(row, field, input, cx);
                        }
                    },
                ));
                input
            });
            inputs.insert(row, row_inputs);
        }
        // Closing the dialog drops the table: a save still waiting goes now.
        subscriptions.push(cx.on_release(|this, cx| {
            if this.save.take().is_some()
                && let Some(changes) = this.changes.take()
            {
                let backend_api = this.backend_api.clone();
                cx.spawn(async move |_| fees::save(&backend_api, &changes).await)
                    .detach();
            }
        }));
        let load = {
            let backend_api = backend_api.clone();
            cx.spawn_in(window, async move |this, cx| {
                let changes = fees::load(&backend_api).await;
                // Fails only when the dialog was closed meanwhile.
                let _ = this.update_in(cx, |this, window, cx| this.loaded(changes, window, cx));
            })
        };
        Self {
            backend_api,
            changes: None,
            inputs,
            errors: BTreeMap::new(),
            save: None,
            _load: load,
            _subscriptions: subscriptions,
        }
    }

    fn loaded(&mut self, changes: FeeChanges, window: &mut Window, cx: &mut Context<Self>) {
        for row in FeeRow::ALL {
            self.show_row(row, &changes.fees(row), window, cx);
        }
        self.changes = Some(changes);
        cx.notify();
    }

    fn show_row(&self, row: FeeRow, fees: &Fees, window: &mut Window, cx: &mut Context<Self>) {
        let Some(inputs) = self.inputs.get(&row) else {
            return;
        };
        for (field, input) in FeeField::ALL.into_iter().zip(inputs) {
            let text = shown(fees.get(field), field);
            input.update(cx, |input, cx| input.set_value(text, window, cx));
        }
    }

    fn edited(
        &mut self,
        row: FeeRow,
        field: FeeField,
        input: &Entity<InputState>,
        cx: &mut Context<Self>,
    ) {
        let parsed = parse(&input.read(cx).value(), field);
        let Some(changes) = &mut self.changes else {
            return;
        };
        match parsed {
            Ok(value) => {
                self.errors.remove(&(row, field));
                changes.set(row, field, value);
                self.schedule_save(cx);
            }
            Err(error) => {
                self.errors.insert((row, field), error);
            }
        }
        cx.notify();
    }

    fn reset(&mut self, row: FeeRow, window: &mut Window, cx: &mut Context<Self>) {
        let Some(changes) = &mut self.changes else {
            return;
        };
        changes.reset(row);
        let fees = changes.fees(row);
        self.errors.retain(|(error_row, _), _| *error_row != row);
        self.show_row(row, &fees, window, cx);
        self.schedule_save(cx);
        cx.notify();
    }

    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        let Some(changes) = self.changes.clone() else {
            return;
        };
        let backend_api = self.backend_api.clone();
        self.save = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            fees::save(&backend_api, &changes).await;
            // Fails only when the dialog was closed meanwhile.
            let _ = this.update(cx, |this, _| this.save = None);
        }));
    }

    fn table_row(&self, row: FeeRow, inputs: &RowInputs, cx: &mut Context<Self>) -> TableRow {
        let loading = self.changes.is_none();
        let can_reset = self
            .changes
            .as_ref()
            .is_some_and(|changes| changes.is_changed(row))
            || self.errors.keys().any(|(error_row, _)| *error_row == row);
        let (exchange, asset_type, fee_type) = row_labels(row);
        let danger = cx.theme().danger;
        let fields = FeeField::ALL.into_iter().zip(inputs).map(|(field, input)| {
            let invalid = self.errors.contains_key(&(row, field));
            column(TableCell::new(), FIELD_WIDTH).child(
                Input::new(input)
                    .small()
                    .disabled(loading)
                    // The focus ring would cover the red while typing.
                    .focus_bordered(!invalid)
                    .when(invalid, |this| this.border_color(danger)),
            )
        });
        TableRow::new()
            .child(column(TableCell::new(), EXCHANGE_WIDTH).child(exchange))
            .child(column(TableCell::new(), ASSET_TYPE_WIDTH).child(asset_type))
            .child(column(TableCell::new(), FEE_TYPE_WIDTH).child(fee_type))
            .children(fields)
            .child(
                column(TableCell::new(), RESET_WIDTH).child(
                    Button::new(("fee-reset", row as usize))
                        .ghost()
                        .xsmall()
                        .icon(assets::IconName::RotateCcw)
                        .tooltip(t!("Settings.fee_reset").to_string())
                        .disabled(!can_reset)
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.reset(row, window, cx)),
                        ),
                ),
            )
    }
}

impl Render for FeeTable {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let head = |width, title: String| {
            column(TableHead::new(), width).child(div().min_w_0().truncate().child(title))
        };
        let header = TableHeader::new().child(
            TableRow::new()
                .child(head(
                    EXCHANGE_WIDTH,
                    t!("Settings.fee_exchange").to_string(),
                ))
                .child(head(
                    ASSET_TYPE_WIDTH,
                    t!("Settings.fee_asset_type").to_string(),
                ))
                .child(head(FEE_TYPE_WIDTH, t!("Settings.fee_type").to_string()))
                .children(FeeField::ALL.map(|field| head(FIELD_WIDTH, column_title(field))))
                .child(column(TableHead::new(), RESET_WIDTH)),
        );
        let rows: Vec<TableRow> = FeeRow::ALL
            .into_iter()
            .filter_map(|row| {
                let inputs = self.inputs.get(&row)?;
                Some(self.table_row(row, inputs, cx))
            })
            .collect();
        let danger = cx.theme().danger;
        let errors = self.errors.iter().map(|((row, field), error)| {
            div()
                .text_sm()
                .text_color(danger)
                .child(error_text(*row, *field, *error))
        });
        let table = Table::new()
            .small()
            .min_w(TABLE_WIDTH)
            .child(header)
            .child(TableBody::new().children(rows));
        v_flex()
            .gap_2()
            .child(div().w_full().child(table).overflow_x_scrollbar())
            .children(errors)
    }
}

/// kit gives every cell an equal share and at least 100px, whatever it holds.
/// A head and the cells under it get the same fixed width and minimum, so the
/// column lines up and nothing spills over.
fn column<E: Styled>(cell: E, width: Rems) -> E {
    cell.w(width).min_w(width)
}

fn decimals(field: FeeField) -> u32 {
    if field.is_rate() {
        RATE_DECIMALS
    } else {
        FIX_DECIMALS
    }
}

/// A rate as a percent; padded to the field's decimals.
fn shown(value: Decimal, field: FeeField) -> String {
    let value = if field.is_rate() {
        value.checked_mul(Decimal::ONE_HUNDRED)
    } else {
        Some(value)
    };
    let Some(value) = value else {
        return "—".to_owned();
    };
    let places = decimals(field);
    let value = value.round_dp_with_strategy(places, RoundingStrategy::MidpointAwayFromZero);
    let places = places as usize;
    format!("{value:.places$}")
}

/// A percent becomes a fraction. Too many decimals is an error, not a
/// rounding: the value is money.
fn parse(text: &str, field: FeeField) -> Result<Decimal, FieldError> {
    let value: Decimal = text
        .trim()
        .replace(',', ".")
        .parse()
        .map_err(|_| FieldError::NotANumber)?;
    if value < Decimal::ZERO {
        return Err(FieldError::Negative);
    }
    if value.normalize().scale() > decimals(field) {
        return Err(FieldError::TooManyDecimals);
    }
    if field.is_rate() {
        value
            .checked_div(Decimal::ONE_HUNDRED)
            .ok_or(FieldError::NotANumber)
    } else {
        Ok(value)
    }
}

/// Exchange, asset type and fee type: codes, the same in every language.
fn row_labels(row: FeeRow) -> (&'static str, &'static str, &'static str) {
    match row {
        FeeRow::FuturesCurrency => ("MOEX", "FUTURES", "currency"),
        FeeRow::FuturesIndex => ("MOEX", "FUTURES", "index"),
        FeeRow::FuturesStock => ("MOEX", "FUTURES", "stock"),
        FeeRow::FuturesCommodity => ("MOEX", "FUTURES", "commodity"),
        FeeRow::FuturesStockPerp => ("MOEX", "FUTURES", "stock_perp"),
        FeeRow::FuturesDigital => ("MOEX", "FUTURES", "digital"),
        FeeRow::Stock => ("MOEX", "STOCK", "—"),
    }
}

fn column_title(field: FeeField) -> String {
    match field {
        FeeField::TakerRate => t!("Settings.fee_taker_rate"),
        FeeField::TakerFix => t!("Settings.fee_taker_fix"),
        FeeField::MakerRate => t!("Settings.fee_maker_rate"),
        FeeField::MakerFix => t!("Settings.fee_maker_fix"),
    }
    .to_string()
}

fn error_text(row: FeeRow, field: FeeField, error: FieldError) -> String {
    let (exchange, asset_type, fee_type) = row_labels(row);
    let problem = match error {
        FieldError::NotANumber => t!("Settings.fee_not_a_number").to_string(),
        FieldError::Negative => t!("Settings.fee_negative").to_string(),
        FieldError::TooManyDecimals => {
            t!("Settings.fee_too_many_decimals", decimals = decimals(field)).to_string()
        }
    };
    t!(
        "Settings.fee_error",
        column = column_title(field),
        row = format!("{exchange} {asset_type} {fee_type}"),
        problem = problem
    )
    .to_string()
}

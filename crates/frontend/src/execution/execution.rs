use std::collections::HashSet;

use backend::api::{service::results::Cycle, si::results::Spread};
use gpui_kit::{
    component::{
        ActiveTheme as _, Sizable as _, WindowExt as _,
        button::Button,
        dialog::{DialogEntrance, DialogFooter},
        input::{
            InlineTokenContext, InputContent, InputToken, TextDecoration, Textarea, TextareaState,
        },
        table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
        tooltip::Tooltip,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;
use uuid::Uuid;

use super::{
    formula::formula_content,
    lot::{LotRow, cycle_lot, spread_lot},
};
use crate::models::{CycleList, Cycles, selected_cycle};

const DIALOG_WIDTH: Rems = rems(60.);
const FORMULA_MIN_ROWS: usize = 1;
const FORMULA_MAX_ROWS: usize = 6;
const STRIKETHROUGH_THICKNESS: Pixels = px(1.);
const LOT_COLUMNS: usize = 3;
/// As kit dims a disabled field: the cycle's lot looks like its formula.
const CYCLE_OPACITY: f32 = 0.5;

struct Execution {
    formula: Entity<TextareaState>,
    /// The formula the spread's cycle trades by, while the spread's differs.
    cycle_formula: Option<Entity<TextareaState>>,
    lot: Vec<LotRow>,
    /// The lot the spread's cycle trades, while the spread's differs.
    cycle_lot: Option<Vec<LotRow>>,
}

pub(crate) fn open(spread: &Spread, cycles: &Entity<Cycles>, window: &mut Window, cx: &mut App) {
    // `close_dialog` closes the top dialog, so two must not stack.
    if window.has_active_dialog(cx) {
        return;
    }
    let lot = spread_lot(spread);
    // Copied out of the model before `cx` is needed to change anything.
    let (cycle_formula, cycle_lot) = {
        let cycle = spread_cycle(cycles.read(cx), spread.id);
        (
            cycle.and_then(|cycle| differing_formula(spread, cycle)),
            cycle.and_then(|cycle| differing_lot(&lot, cycle)),
        )
    };
    let title = SharedString::from(t!("Execution.title", spread = spread.name).to_string());
    let execution = cx.new(|cx| Execution {
        formula: formula_field(spread_formula(spread), window, cx),
        cycle_formula: cycle_formula.map(|content| struck_formula_field(content, window, cx)),
        lot,
        cycle_lot,
    });
    window.open_dialog(cx, move |dialog, window, _| {
        let close = Button::new("execution-close")
            .label(t!("Execution.close").to_string())
            .on_click(|_, window, cx| window.close_dialog(cx));
        dialog
            .title(div().truncate().child(title.clone()))
            .w(DIALOG_WIDTH.to_pixels(window.rem_size()))
            .centered()
            .entrance(DialogEntrance::Fade)
            .child(execution.clone())
            .footer(DialogFooter::new().child(close))
    });
}

/// `None` without a loaded list, or with no cycle or several for the spread.
fn spread_cycle(cycles: &Cycles, spread_id: Uuid) -> Option<&Cycle> {
    let CycleList::Loaded(list) = cycles.list() else {
        return None;
    };
    selected_cycle(list, Some(spread_id))
}

fn spread_formula(spread: &Spread) -> InputContent {
    let tickers: HashSet<&str> = spread
        .assets
        .iter()
        .map(|asset| asset.ticker.as_str())
        .collect();
    formula_content(
        spread.trading_signal_formula.as_deref().unwrap_or_default(),
        &tickers,
    )
}

/// The cycle's formula as its field shows it; `None` while it equals the
/// spread's. The cycle gets the spread's formula as is, so an unchanged one is
/// equal to the byte.
fn differing_formula(spread: &Spread, cycle: &Cycle) -> Option<InputContent> {
    if spread.trading_signal_formula.as_deref() == Some(cycle.trading_signal_formula.as_str()) {
        return None;
    }
    let tickers: HashSet<&str> = cycle
        .assets
        .iter()
        .map(|asset| asset.ticker.as_str())
        .collect();
    Some(formula_content(&cycle.trading_signal_formula, &tickers))
}

/// The cycle's lot; `None` while it equals the spread's `lot`.
fn differing_lot(lot: &[LotRow], cycle: &Cycle) -> Option<Vec<LotRow>> {
    let cycle_lot = cycle_lot(cycle);
    (cycle_lot != lot).then_some(cycle_lot)
}

/// The kit field keeps the placeholder; the language cannot change while the
/// dialog is open.
fn formula_field(
    content: InputContent,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextareaState> {
    cx.new(|cx| {
        let mut field = TextareaState::new(window, cx)
            .auto_grow(FORMULA_MIN_ROWS, FORMULA_MAX_ROWS)
            .placeholder(t!("Execution.no_formula").to_string());
        field.set_value(content, window, cx);
        field
    })
}

fn struck_formula_field(
    content: InputContent,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextareaState> {
    let field = formula_field(content, window, cx);
    field.update(cx, |field, cx| {
        let len = field.text().len();
        field.set_decorations(vec![struck_through(len)], cx)
    });
    field
}

fn struck_through(len: usize) -> TextDecoration {
    TextDecoration::new(
        0..len,
        HighlightStyle {
            strikethrough: Some(StrikethroughStyle {
                thickness: STRIKETHROUGH_THICKNESS,
                color: None,
            }),
            ..Default::default()
        },
    )
}

fn lot_table(id: &'static str, rows: &[LotRow], cx: &App) -> Table {
    let header = TableHeader::new().child(
        TableRow::new()
            .child(TableHead::new().child(t!("Execution.ticker").to_string()))
            .child(TableHead::new().child(t!("Execution.direction").to_string()))
            .child(
                TableHead::new()
                    .text_right()
                    .child(t!("Execution.size").to_string()),
            ),
    );
    let body = if rows.is_empty() {
        TableBody::new().child(
            TableRow::new().child(
                TableCell::new().col_span(LOT_COLUMNS).child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child(t!("Execution.no_lot").to_string()),
                ),
            ),
        )
    } else {
        TableBody::new().children(rows.iter().map(lot_row))
    };
    // Framed as kit frames a bordered `DataTable`.
    Table::new()
        .id(id)
        .small()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(cx.theme().border)
        .child(header)
        .child(body)
}

fn lot_row(row: &LotRow) -> TableRow {
    let direction = if row.is_direct {
        t!("Execution.direct")
    } else {
        t!("Execution.reverse")
    };
    TableRow::new()
        .child(TableCell::new().child(row.ticker.clone()))
        .child(TableCell::new().child(direction.to_string()))
        .child(
            TableCell::new()
                .text_right()
                .child(row.size.normalize().to_string()),
        )
}

fn in_cycle_tooltip(window: &mut Window, cx: &mut App) -> AnyView {
    Tooltip::new(t!("Execution.in_cycle").to_string()).build(window, cx)
}

fn section_label(text: String, cx: &App) -> Div {
    div()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(text)
}

fn chip(token: &InlineTokenContext, cx: &App) -> InputToken {
    let primary = cx.theme().primary;
    InputToken::new(token).when(!token.is_selected(), |chip| chip.border_color(primary))
}

/// Text decorations do not reach a chip: it is struck on its own.
fn cycle_formula_view(field: &Entity<TextareaState>) -> Stateful<Div> {
    div()
        .id("execution-cycle-formula")
        .tooltip(in_cycle_tooltip)
        .child(
            Textarea::new(field)
                .disabled(true)
                .token(|token, _, cx| chip(token, cx).line_through()),
        )
}

impl Render for Execution {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cycle_formula = self.cycle_formula.as_ref().map(cycle_formula_view);
        let cycle_lot = self.cycle_lot.as_ref().map(|rows| {
            div()
                .id("execution-cycle-lot")
                .opacity(CYCLE_OPACITY)
                .tooltip(in_cycle_tooltip)
                .child(lot_table("execution-cycle-lot-table", rows, cx))
        });
        let formula = v_flex()
            .gap_1()
            .child(section_label(t!("Execution.formula").to_string(), cx))
            .children(cycle_formula)
            .child(
                Textarea::new(&self.formula)
                    .readonly(true)
                    .token(|token, _, cx| chip(token, cx)),
            );
        let spread_lot = lot_table("execution-lot-table", &self.lot, cx);
        let lot = v_flex()
            .gap_1()
            .child(section_label(t!("Execution.lot").to_string(), cx))
            .children(cycle_lot)
            .child(spread_lot);
        v_flex().gap_4().child(formula).child(lot)
    }
}

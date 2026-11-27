use std::{collections::HashMap, rc::Rc};

use gpui_kit::{
    component::{
        ActiveTheme as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        menu::{DropdownMenu as _, PopupMenuItem},
        table::{Column, ColumnSort, TableDelegate, TableState},
        tooltip::Tooltip,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;

use super::{
    display_settings::{NAME_FIELD, STATUS_FIELD, ValueColumn},
    sort::{Direction, Sort},
    spread_status::SpreadStatus,
    spread_table::SpreadTable,
    user_display_settings::View,
    value_format::format_value,
};
use crate::models::LiveSpreads;

/// Together they fit the spreads panel at its start width.
const NAME_WIDTH: Rems = rems(8.5);
const VALUE_WIDTH: Rems = rems(6.);
const STATUS_WIDTH: Rems = rems(1.75);
const STATUS_DOT: Rems = rems(0.5);

pub(super) type OnParameter = Rc<dyn Fn(&str, &mut Window, &mut App)>;
/// `None` turns sorting off.
pub(super) type OnSort = Rc<dyn Fn(&Option<Sort>, &mut Window, &mut App)>;

/// What the table shows.
pub(super) struct Shown {
    pub(super) view: View,
    /// Its rows are already in the order of `sort`.
    pub(super) table: Rc<SpreadTable>,
    /// By a column of this view.
    pub(super) sort: Option<Sort>,
    /// The compact view's value column.
    pub(super) parameter: Option<ValueColumn>,
    /// The user's widths in rem, by field; missing ones are the defaults.
    pub(super) widths: HashMap<String, f32>,
}

enum Col<'a> {
    Status,
    Name,
    Value(&'a ValueColumn),
}

/// The kit table's delegate for a collection's spreads, in both views.
/// Compact: the spread's name and one parameter, chosen in that column's
/// header. Full: status, name and every visible column; status and name
/// stay in place when the table scrolls sideways.
pub(super) struct SpreadsDelegate {
    shown: Shown,
    /// A row's status comes from its latest event, each value from the latest
    /// ready event that carried it; until then, from the loaded spread.
    live_spreads: Entity<LiveSpreads>,
    on_parameter: OnParameter,
    on_sort: OnSort,
}

impl SpreadsDelegate {
    pub(super) fn new(
        live_spreads: Entity<LiveSpreads>,
        on_parameter: OnParameter,
        on_sort: OnSort,
    ) -> Self {
        Self {
            shown: Shown {
                view: View::Compact,
                table: Rc::default(),
                sort: None,
                parameter: None,
                widths: HashMap::new(),
            },
            live_spreads,
            on_parameter,
            on_sort,
        }
    }

    pub(super) fn sort(&self) -> Option<&Sort> {
        self.shown.sort.as_ref()
    }

    /// The only way to change what is shown: the columns may change, and the
    /// kit rebuilds its header from them only on `refresh`.
    pub(super) fn show(
        state: &mut TableState<Self>,
        shown: Shown,
        cx: &mut Context<TableState<Self>>,
    ) {
        state.delegate_mut().shown = shown;
        state.refresh(cx);
        cx.notify();
    }

    /// The only place that knows which index is which column.
    fn col(&self, col_ix: usize) -> Option<Col<'_>> {
        match (self.shown.view, col_ix) {
            (View::Compact, 0) => Some(Col::Name),
            (View::Compact, 1) => self.shown.parameter.as_ref().map(Col::Value),
            (View::Compact, _) => None,
            (View::Full, 0) => Some(Col::Status),
            (View::Full, 1) => Some(Col::Name),
            (View::Full, ix) => self.shown.table.columns.get(ix - 2).map(Col::Value),
        }
    }

    /// The field of the column at `col_ix`, as the user's widths are keyed;
    /// `None` for the status column, which cannot be resized.
    pub(super) fn field(&self, col_ix: usize) -> Option<&str> {
        match self.col(col_ix)? {
            Col::Status => None,
            Col::Name => Some(NAME_FIELD),
            Col::Value(column) => Some(column.field.as_str()),
        }
    }

    /// The user's width for `column`, else `default`. Clamped like a dragged
    /// one: the font may have grown since it was stored.
    fn sized(&self, column: Column, default: Rems, rem: Pixels) -> Column {
        let width = self
            .shown
            .widths
            .get(column.key.as_ref())
            .map_or(default, |&width| rems(width))
            .to_pixels(rem)
            .clamp(column.min_width, column.max_width);
        column.width(width)
    }

    fn column_sort(&self, field: &str) -> ColumnSort {
        match &self.shown.sort {
            Some(sort) if sort.field == field => match sort.direction {
                Direction::Ascending => ColumnSort::Ascending,
                Direction::Descending => ColumnSort::Descending,
            },
            _ => ColumnSort::Default,
        }
    }

    fn parameter_button(&self, parameter: &ValueColumn) -> impl IntoElement + use<> {
        let table = self.shown.table.clone();
        let on_parameter = self.on_parameter.clone();
        let shown_field = parameter.field.clone();
        Button::new("compact-parameter")
            .ghost()
            .xsmall()
            .label(parameter.title.clone())
            // A long title gives way to the sort icon.
            .flex_shrink_1()
            .min_w_0()
            .dropdown_caret(true)
            .when_some(parameter.tooltip.clone(), |button, tooltip| {
                button.tooltip(tooltip)
            })
            .dropdown_menu(move |menu, _, _| {
                table
                    .columns
                    .iter()
                    .fold(menu.scrollable(true), |menu, column| {
                        let field = column.field.clone();
                        let on_parameter = on_parameter.clone();
                        menu.item(
                            PopupMenuItem::new(column.title.clone())
                                .checked(column.field == shown_field)
                                .on_click(move |_, window, cx| on_parameter(&field, window, cx)),
                        )
                    })
            })
    }
}

impl TableDelegate for SpreadsDelegate {
    fn columns_count(&self, _: &App) -> usize {
        (0..)
            .take_while(|&col_ix| self.col(col_ix).is_some())
            .count()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.shown.table.rows.len()
    }

    fn column(&self, col_ix: usize, cx: &App) -> Column {
        let rem = cx.theme().font_size;
        match self.col(col_ix) {
            Some(Col::Status) => Column::new(STATUS_FIELD, "")
                .width(STATUS_WIDTH.to_pixels(rem))
                .p_0()
                .resizable(false)
                .fixed_left(),
            Some(Col::Value(column)) => self.sized(
                Column::new(column.field.clone(), column.title.clone())
                    .text_right()
                    .sort(self.column_sort(&column.field)),
                VALUE_WIDTH,
                rem,
            ),
            Some(Col::Name) | None => self.sized(
                Column::new(NAME_FIELD, t!("SpreadsBrowser.spread").to_string())
                    .fixed_left()
                    .sort(self.column_sort(NAME_FIELD)),
                NAME_WIDTH,
                rem,
            ),
        }
    }

    /// Deferred: the table is being updated here, and showing the new order
    /// updates it again.
    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        let Some(field) = self.field(col_ix) else {
            return;
        };
        let direction = match sort {
            ColumnSort::Ascending => Some(Direction::Ascending),
            ColumnSort::Descending => Some(Direction::Descending),
            ColumnSort::Default => None,
        };
        let sort = direction.map(|direction| Sort {
            field: field.to_owned(),
            direction,
        });
        let on_sort = self.on_sort.clone();
        window.defer(cx, move |window, cx| on_sort(&sort, window, cx));
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        match (self.shown.view, self.col(col_ix)) {
            (View::Compact, Some(Col::Value(parameter))) => h_flex()
                .size_full()
                .min_w_0()
                .overflow_hidden()
                .justify_end()
                .child(self.parameter_button(parameter))
                .into_any_element(),
            (View::Full, Some(Col::Value(column))) => {
                // Without a tooltip of its own, the title: it may be cut off.
                let tooltip = SharedString::from(
                    column
                        .tooltip
                        .clone()
                        .unwrap_or_else(|| column.title.clone()),
                );
                div()
                    .id(("spreads-th", col_ix))
                    .size_full()
                    .truncate()
                    .child(column.title.clone())
                    .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
                    .into_any_element()
            }
            _ => div()
                .size_full()
                .truncate()
                .child(self.column(col_ix, cx).name)
                .into_any_element(),
        }
    }

    /// A row not ready to trade takes no clicks: a layer over the whole row
    /// stops the press before the kit's row starts a click.
    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> Stateful<Div> {
        let is_blocked = self
            .shown
            .table
            .rows
            .get(row_ix)
            .is_some_and(|row| !row.is_ready_to_trade);
        div().id(("row", row_ix)).when(is_blocked, |this| {
            this.cursor_not_allowed().child(
                div()
                    .absolute()
                    .inset_0()
                    // The row's bottom border takes clicks too.
                    .bottom(px(-1.))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
            )
        })
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let (Some(row), Some(col)) = (self.shown.table.rows.get(row_ix), self.col(col_ix)) else {
            return div().into_any_element();
        };
        let live = self.live_spreads.read(cx).spread(row.spread.id);
        let text = match col {
            Col::Status => {
                let status = live.map_or(row.status, |live| {
                    SpreadStatus::new(&live.status, live.is_ready)
                });
                return status_dot(row_ix, status, cx).into_any_element();
            }
            Col::Name if !row.is_ready_to_trade => {
                return not_ready_name(row_ix, row.spread.name.clone(), cx).into_any_element();
            }
            Col::Name => Some(row.spread.name.clone()),
            Col::Value(column) => row
                .value(live.map(|live| &live.variables), &column.field)
                .and_then(|value| format_value(value, column.format)),
        };
        div()
            .truncate()
            .children(text.map(SharedString::from))
            .into_any_element()
    }
}

/// The name of a spread not ready to trade; why, in the tooltip.
fn not_ready_name(row_ix: usize, name: String, cx: &App) -> impl IntoElement + use<> {
    let reason = SharedString::from(t!("SpreadsBrowser.not_ready_to_trade").to_string());
    div()
        .id(("spread-name", row_ix))
        .size_full()
        .truncate()
        .text_color(cx.theme().muted_foreground)
        .child(name)
        .tooltip(move |window, cx| Tooltip::new(reason.clone()).build(window, cx))
}

/// A dot in the theme's colour for the state; its name in the tooltip.
fn status_dot(row_ix: usize, status: SpreadStatus, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let (color, label) = match status {
        SpreadStatus::Active => (theme.success, t!("SpreadsBrowser.status_active")),
        SpreadStatus::Loading => (theme.warning, t!("SpreadsBrowser.status_loading")),
        SpreadStatus::Paused => (theme.muted_foreground, t!("SpreadsBrowser.status_paused")),
        SpreadStatus::Error => (theme.danger, t!("SpreadsBrowser.status_error")),
    };
    let label = SharedString::from(label.to_string());
    h_flex()
        .id(("spread-status", row_ix))
        .size_full()
        .justify_center()
        .child(div().size(STATUS_DOT).rounded_full().bg(color))
        .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
}

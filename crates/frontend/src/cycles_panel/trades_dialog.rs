use backend::api::{
    Side, TradeDirection,
    service::{errors::Error as ServiceError, queries::GetTrades, results::Trade},
};
use chrono::Local;
use gpui_kit::{
    component::{
        ActiveTheme as _, Sizable as _, Size, WindowExt as _,
        dialog::DialogEntrance,
        table::{Column, DataTable, TableDelegate, TableState},
        tooltip::Tooltip,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;

use super::labels;
use crate::BackendAPI;

/// Fits a 19-digit exchange number.
const ID_WIDTH: Rems = rems(13.);
const TIME_WIDTH: Rems = rems(11.);
const TICKER_WIDTH: Rems = rems(8.);
const SIDE_WIDTH: Rems = rems(6.5);
const PRICE_WIDTH: Rems = rems(6.);
const SIZE_WIDTH: Rems = rems(5.);
/// kit's table ends with an empty column this wide.
const LAST_COLUMN_WIDTH: Rems = rems(0.75);
/// On each side. Set here rather than left to kit's fixed 16px, so the
/// dialog's width and the columns' are in the same unit.
const DIALOG_PADDING: Rems = rems(1.);
/// The columns at their start widths fit without scrolling.
const DIALOG_WIDTH: Rems = rems(
    ID_WIDTH.0 * 2.
        + TIME_WIDTH.0
        + TICKER_WIDTH.0
        + SIDE_WIDTH.0
        + PRICE_WIDTH.0
        + SIZE_WIDTH.0
        + LAST_COLUMN_WIDTH.0
        + DIALOG_PADDING.0 * 2.,
);
/// kit's dialog surface has a 1px border on each side, inside its width.
const DIALOG_BORDERS: Pixels = px(2.);
/// Local time, as the cycle's date plus seconds and milliseconds: the legs of
/// one fill usually land within a second.
const TIME_FORMAT: &str = "%d.%m.%y %H:%M:%S%.3f";
/// More rows scroll.
const MAX_VISIBLE_ROWS: usize = 10;
const TABLE_SIZE: Size = Size::Small;

enum TradeList {
    Loading,
    Failed,
    Empty,
    Loaded(Entity<TableState<TradesDelegate>>),
}

/// The trades of a cycle or of one of its orders, read once when the dialog
/// opens; after a failure the user opens it again. Lives as long as its
/// dialog.
pub(super) struct TradesDialog {
    trades: TradeList,
    _task: Task<()>,
}

impl TradesDialog {
    pub(super) fn open(
        backend_api: BackendAPI,
        query: GetTrades,
        title: String,
        window: &mut Window,
        cx: &mut App,
    ) {
        // `close_dialog` closes the top dialog, so two must not stack.
        if window.has_active_dialog(cx) {
            return;
        }
        let trades = cx.new(|cx| Self {
            trades: TradeList::Loading,
            _task: load(backend_api, query, window, cx),
        });
        window.open_dialog(cx, move |dialog, window, _| {
            dialog
                .title(title.clone())
                .w(DIALOG_WIDTH.to_pixels(window.rem_size()) + DIALOG_BORDERS)
                .px(DIALOG_PADDING)
                .centered()
                .entrance(DialogEntrance::Fade)
                .child(trades.clone())
        });
    }

    /// The backend logs the failure.
    fn loaded(
        &mut self,
        result: Result<Vec<Trade>, ServiceError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.trades = match result {
            Ok(list) if list.is_empty() => TradeList::Empty,
            Ok(mut list) => {
                // The backend gives them in no particular order.
                list.sort_by(|a, b| {
                    a.timestamp
                        .cmp(&b.timestamp)
                        .then_with(|| a.trade_id.cmp(&b.trade_id))
                });
                let delegate = TradesDelegate { trades: list };
                TradeList::Loaded(cx.new(|cx| {
                    TableState::new(delegate, window, cx)
                        .row_selectable(false)
                        .col_selectable(false)
                        .col_movable(false)
                        .sortable(false)
                }))
            }
            Err(_) => TradeList::Failed,
        };
        cx.notify();
    }
}

fn load(
    backend_api: BackendAPI,
    query: GetTrades,
    window: &mut Window,
    cx: &mut Context<TradesDialog>,
) -> Task<()> {
    cx.spawn_in(window, async move |dialog, cx| {
        let result = backend_api.get_trades(&query).await;
        // Fails only when the dialog was closed meanwhile.
        let _ = dialog.update_in(cx, |dialog, window, cx| dialog.loaded(result, window, cx));
    })
}

#[derive(Clone, Copy)]
enum Col {
    TradeId,
    OrderId,
    Time,
    Ticker,
    Side,
    Price,
    Size,
}

impl Col {
    const ALL: [Col; 7] = [
        Col::TradeId,
        Col::OrderId,
        Col::Time,
        Col::Ticker,
        Col::Side,
        Col::Price,
        Col::Size,
    ];

    /// Numbers line up on the right.
    fn is_number(self) -> bool {
        match self {
            Col::Price | Col::Size => true,
            Col::TradeId | Col::OrderId | Col::Time | Col::Ticker | Col::Side => false,
        }
    }
}

/// The kit table's delegate for the loaded trades, oldest first.
struct TradesDelegate {
    trades: Vec<Trade>,
}

impl TableDelegate for TradesDelegate {
    fn columns_count(&self, _: &App) -> usize {
        Col::ALL.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.trades.len()
    }

    fn column(&self, col_ix: usize, cx: &App) -> Column {
        let rem = cx.theme().font_size;
        let col = Col::ALL.get(col_ix).copied().unwrap_or(Col::TradeId);
        let (key, title, width) = match col {
            Col::TradeId => ("trade_id", t!("CyclesPanel.trade_id"), ID_WIDTH),
            Col::OrderId => ("order_id", t!("CyclesPanel.trade_order_id"), ID_WIDTH),
            Col::Time => ("time", t!("CyclesPanel.trade_time"), TIME_WIDTH),
            Col::Ticker => ("ticker", t!("CyclesPanel.trade_ticker"), TICKER_WIDTH),
            Col::Side => ("side", t!("CyclesPanel.trade_side"), SIDE_WIDTH),
            Col::Price => ("price", t!("CyclesPanel.trade_price"), PRICE_WIDTH),
            Col::Size => ("size", t!("CyclesPanel.trade_size"), SIZE_WIDTH),
        };
        let column = Column::new(key, title.to_string()).width(width.to_pixels(rem));
        if col.is_number() {
            column.text_right()
        } else {
            column
        }
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        div()
            .size_full()
            .truncate()
            .child(self.column(col_ix, cx).name)
    }

    /// Cut short with «…» when the column is narrow; the whole text in the
    /// tooltip.
    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let (Some(trade), Some(&col)) = (self.trades.get(row_ix), Col::ALL.get(col_ix)) else {
            return div().into_any_element();
        };
        let text = SharedString::from(cell_text(trade, col));
        let tooltip = text.clone();
        div()
            // kit wraps each cell of each row in its own element.
            .id(("trade-cell", col_ix))
            .truncate()
            .map(|cell| match (col, side_direction(trade.side)) {
                (Col::Side, Some(direction)) => cell.child(labels::side(direction, cx)),
                _ => cell.child(text),
            })
            .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
            .into_any_element()
    }
}

fn cell_text(trade: &Trade, col: Col) -> String {
    match col {
        Col::TradeId => trade.trade_id.clone(),
        Col::OrderId => trade.order_id.clone(),
        Col::Time => trade
            .timestamp
            .with_timezone(&Local)
            .format(TIME_FORMAT)
            .to_string(),
        Col::Ticker => trade.trade_ticker.clone(),
        Col::Side => side_direction(trade.side).map_or_else(|| "—".to_owned(), labels::side_text),
        Col::Price => labels::number(Some(trade.price)),
        Col::Size => labels::number(Some(trade.size)),
    }
}

fn side_direction(side: Side) -> Option<TradeDirection> {
    match side {
        Side::Buy => Some(TradeDirection::Buy),
        Side::Sell => Some(TradeDirection::Sell),
        Side::Unspecified => None,
    }
}

/// The header and every row, up to `MAX_VISIBLE_ROWS`: the kit table
/// scrolls inside a height it is given.
fn table_height(rows: usize) -> Pixels {
    TABLE_SIZE.table_row_height() * (rows.min(MAX_VISIBLE_ROWS) + 1) as f32
}

fn note(text: impl ToString, color: Hsla) -> Div {
    div().text_sm().text_color(color).child(text.to_string())
}

impl Render for TradesDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        match &self.trades {
            TradeList::Loading => note(t!("CyclesPanel.trades_loading"), muted).into_any_element(),
            TradeList::Failed => {
                note(t!("CyclesPanel.trades_failed"), cx.theme().danger).into_any_element()
            }
            TradeList::Empty => note(t!("CyclesPanel.no_trades"), muted).into_any_element(),
            TradeList::Loaded(table) => {
                let rows = table.read(cx).delegate().trades.len();
                div()
                    .h(table_height(rows))
                    .child(DataTable::new(table).with_size(TABLE_SIZE).bordered(false))
                    .into_any_element()
            }
        }
    }
}

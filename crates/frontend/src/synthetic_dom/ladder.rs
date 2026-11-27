use rust_decimal::Decimal;

use super::book::SyntheticBook;

/// The most rows drawn above and below the centre row: enough for a tall screen.
pub(super) const HALF_ROWS: i64 = 60;

/// Which price each row of the DOM shows. A row keeps its price when the
/// market moves, so a click lands on the price the user aimed at. Prices
/// change only on scrolling, centring, another cycle or a new price step.
/// The step changes with the compression and with the market.
#[derive(Debug, Default)]
pub(super) struct Ladder {
    grid: Option<Grid>,
    /// Rows moved up (to higher prices) from the centre. A fraction keeps
    /// pixel wheel input until it makes a whole row.
    scroll: Decimal,
}

#[derive(Clone, Copy, Debug)]
struct Grid {
    center: Decimal,
    step: Decimal,
}

impl Ladder {
    /// Another cycle: the next book centres a new grid.
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    /// A new step, or no grid yet, centres a new grid on the book;
    /// otherwise the rows stay where they are. `true` for a new grid: rows
    /// now stand at other prices.
    pub(super) fn rebuilt(&mut self, book: &SyntheticBook) -> bool {
        let step = book.display_step();
        if self.grid.is_some_and(|grid| grid.step == step) {
            return false;
        }
        self.scroll = Decimal::ZERO;
        self.grid = book.center().map(|center| Grid { center, step });
        true
    }

    /// The same step, centred on the book's best prices again.
    pub(super) fn recenter(&mut self, book: &SyntheticBook) {
        self.grid = None;
        self.rebuilt(book);
    }

    /// The price of the row drawn at `position`, counted from the top.
    pub(super) fn position_price(&self, position: usize) -> Option<Decimal> {
        let position = i64::try_from(position).ok()?;
        self.row_price(HALF_ROWS.checked_sub(position)?)
    }

    /// No grid after a book only when its centre price overflows.
    pub(super) fn has_grid(&self) -> bool {
        self.grid.is_some()
    }

    /// The price of the row `row` rows above the centre row (below if negative).
    pub(super) fn row_price(&self, row: i64) -> Option<Decimal> {
        let grid = self.grid?;
        let offset = Decimal::from(row)
            .checked_add(self.scroll.round())?
            .checked_mul(grid.step)?;
        grid.center.checked_add(offset)
    }

    /// Up is positive. The centre row stays within the occupied prices; a
    /// grid already beyond them (the market moved away) may stay there and
    /// scroll back.
    pub(super) fn scroll_by(&mut self, rows: Decimal, book: &SyntheticBook) {
        let Some(grid) = self.grid else {
            return;
        };
        let Some(next) = self.scroll.checked_add(rows) else {
            return;
        };
        let previous = self.scroll;
        self.scroll = match bounds(grid, book) {
            Some((low, high)) => next.clamp(low.min(previous), high.max(previous)),
            None => next,
        };
    }
}

/// Scroll range in rows that keeps the centre row within the occupied
/// prices, always including the centred view.
fn bounds(grid: Grid, book: &SyntheticBook) -> Option<(Decimal, Decimal)> {
    let (low, high) = book.occupied_range()?;
    let rows = |price: Decimal| price.checked_sub(grid.center)?.checked_div(grid.step);
    Some((
        rows(low)?.min(Decimal::ZERO),
        rows(high)?.max(Decimal::ZERO),
    ))
}

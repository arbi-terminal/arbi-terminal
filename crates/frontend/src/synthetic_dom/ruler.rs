//! The ruler shows how many lots the book has from the best price to one of
//! its rows, and their average price. This picks the row by the pointer: an
//! empty row is never picked. The book does the counting.
//! Pure: no GUI.

use rust_decimal::Decimal;

use super::book::{BookSide, SyntheticBook};

/// The side and the occupied price last picked under the pointer.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Ruler {
    picked: Option<(BookSide, Decimal)>,
}

impl Ruler {
    /// The pointer left the ladder, or the grid moved. `true` if something
    /// was picked.
    pub(super) fn clear(&mut self) -> bool {
        self.picked.take().is_some()
    }

    /// The pointer is over the row at `price`. An occupied row is picked; an
    /// empty one keeps the pick on its side, or starts the side from the
    /// nearest occupied row toward the best. An empty row inside the spread
    /// keeps whatever was picked. `true` if the pick changed.
    pub(super) fn hovered(&mut self, price: Decimal, book: &SyntheticBook) -> bool {
        let before = self.picked;
        let picked_side = before.map(|(side, _)| side);
        let row_side = match (
            book.lots(BookSide::Ask, price),
            book.lots(BookSide::Bid, price),
        ) {
            // The two bests on one row: stay on the side already measured.
            (Some(_), Some(_)) => Some(picked_side.unwrap_or(BookSide::Ask)),
            (Some(_), None) => Some(BookSide::Ask),
            (None, Some(_)) => Some(BookSide::Bid),
            (None, None) => None,
        };
        if let Some(side) = row_side {
            self.picked = Some((side, price));
        } else if let Some(side) = empty_row_side(price, book)
            && picked_side != Some(side)
        {
            self.picked = book
                .occupied_toward_best(side, price)
                .map(|price| (side, price));
        }
        self.picked != before
    }

    /// The measured level in this book: the picked price, or, if the market
    /// emptied it, the nearest occupied one toward the best — the best
    /// itself when the best moved past it.
    pub(super) fn level(&self, book: &SyntheticBook) -> Option<(BookSide, Decimal)> {
        let (side, price) = self.picked?;
        book.occupied_toward_best(side, price)
            .or_else(|| book.best(side))
            .map(|price| (side, price))
    }
}

/// Above the best ask is the ask side, below the best bid the bid side;
/// between them, neither.
fn empty_row_side(price: Decimal, book: &SyntheticBook) -> Option<BookSide> {
    if book.best(BookSide::Ask).is_some_and(|best| price > best) {
        Some(BookSide::Ask)
    } else if book.best(BookSide::Bid).is_some_and(|best| price < best) {
        Some(BookSide::Bid)
    } else {
        None
    }
}

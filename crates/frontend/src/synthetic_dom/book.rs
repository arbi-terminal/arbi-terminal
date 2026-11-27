//! The order book of the whole spread, built from the order books of its
//! legs: how many whole spread lots can be bought or sold, by price bucket.
//! Pure: no GUI, no network.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use backend::api::{
    CycleStatus,
    service::results::{Asset, Cycle, OrderBook},
};
use rust_decimal::Decimal;

use super::formula::Formula;

/// Any formula with a division shows prices on this tick.
const FIXED_DIVISION_TICK: Decimal = Decimal::from_parts(1, 0, 0, false, 4);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BookSide {
    /// Buying the spread.
    Ask,
    /// Selling the spread.
    Bid,
}

/// Why the book cannot be built. Tickers are the formula's names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum BookError {
    /// Division by zero or overflow.
    Calculation,
    UnreadableTradingSignalFormula,
    NoTickers,
    UnknownTicker(String),
    DuplicateTicker(String),
    /// `step_size` or `tick_size` not above zero.
    InvalidSteps(String),
    /// Synthetic lot not above zero.
    InvalidLot(String),
    /// No asset of the formula has a synthetic lot.
    NoLots,
    LotNotMultipleOfStep {
        ticker: String,
        lot: Decimal,
        step: Decimal,
    },
    CrossedBook(String),
    /// The formula does not depend on the leg's price.
    NoDirection(String),
    /// The leg's derivative changes sign within the consumed depth.
    DirectionChanges(String),
    NoTick,
}

pub(super) fn checked(value: Option<Decimal>) -> Result<Decimal, BookError> {
    value.ok_or(BookError::Calculation)
}

/// One bucket: whole lots and what they cost at their execution prices.
#[derive(Clone, Copy, Debug, Default)]
struct Level {
    lots: Decimal,
    /// Σ(batch price × batch lots): the ruler's average needs the execution
    /// prices, not the bucket's.
    notional: Decimal,
}

/// What the ruler measures from the best through one level.
#[derive(Clone, Copy, Debug)]
pub(super) struct RulerTotal {
    pub(super) lots: Decimal,
    /// By execution price, not by bucket.
    pub(super) average: Decimal,
}

/// Whole synthetic lots by bucket price; only occupied prices are kept.
#[derive(Debug, Default)]
pub(super) struct SyntheticBook {
    asks: BTreeMap<Decimal, Level>,
    bids: BTreeMap<Decimal, Level>,
    /// The first lot's price on each side, before bucketing.
    executable_ask: Option<Decimal>,
    executable_bid: Option<Decimal>,
    base_tick: Decimal,
    /// The formula divides: the base tick does not follow prices.
    is_tick_fixed: bool,
    compression: u32,
    /// `base_tick × compression`.
    display_step: Decimal,
}

impl SyntheticBook {
    pub(super) fn display_step(&self) -> Decimal {
        self.display_step
    }

    pub(super) fn base_tick(&self) -> Decimal {
        self.base_tick
    }

    pub(super) fn is_tick_fixed(&self) -> bool {
        self.is_tick_fixed
    }

    pub(super) fn compression(&self) -> u32 {
        self.compression
    }

    /// The unrounded best: what one lot costs now.
    pub(super) fn executable_best(&self, side: BookSide) -> Option<Decimal> {
        match side {
            BookSide::Ask => self.executable_ask,
            BookSide::Bid => self.executable_bid,
        }
    }

    /// ASK − BID, unrounded; `None` with a side empty.
    pub(super) fn spread(&self) -> Option<Decimal> {
        self.executable_ask?.checked_sub(self.executable_bid?)
    }

    /// Halfway between the unrounded bests; `None` with a side empty.
    pub(super) fn mid(&self) -> Option<Decimal> {
        self.executable_ask?
            .checked_add(self.executable_bid?)?
            .checked_div(Decimal::TWO)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.asks.is_empty() && self.bids.is_empty()
    }

    /// Whole lots at a bucket price; `Decimal` compares by value, so a row's
    /// price finds its bucket whatever its scale.
    pub(super) fn lots(&self, side: BookSide, price: Decimal) -> Option<Decimal> {
        self.side(side).get(&price).map(|level| level.lots)
    }

    /// The occupied bucket nearest to `price` on the way to the side's best,
    /// `price` itself included: at or below it for asks, at or above for bids.
    pub(super) fn occupied_toward_best(&self, side: BookSide, price: Decimal) -> Option<Decimal> {
        match side {
            BookSide::Ask => self.asks.range(..=price).next_back(),
            BookSide::Bid => self.bids.range(price..).next(),
        }
        .map(|(price, _)| *price)
    }

    /// How many whole lots the side has from its best price through `price`,
    /// and their average execution price. `None` when there are none or the
    /// sums overflow.
    pub(super) fn ruler(&self, side: BookSide, price: Decimal) -> Option<RulerTotal> {
        let (lots, notional) = match side {
            BookSide::Ask => total(self.asks.range(..=price).map(|(_, level)| level)),
            BookSide::Bid => total(self.bids.range(price..).map(|(_, level)| level)),
        }?;
        if lots.is_zero() {
            return None;
        }
        Some(RulerTotal {
            lots,
            average: notional.checked_div(lots)?,
        })
    }

    /// The best bucket: lowest ask, highest bid.
    pub(super) fn best(&self, side: BookSide) -> Option<Decimal> {
        match side {
            BookSide::Ask => self.asks.first_key_value(),
            BookSide::Bid => self.bids.last_key_value(),
        }
        .map(|(price, _)| *price)
    }

    /// The midpoint of the best buckets on the grid; one side's best when
    /// the other is empty.
    pub(super) fn center(&self) -> Option<Decimal> {
        let mid = match (self.best(BookSide::Ask), self.best(BookSide::Bid)) {
            (Some(ask), Some(bid)) => ask.checked_add(bid)?.checked_div(Decimal::TWO)?,
            (Some(price), None) | (None, Some(price)) => price,
            (None, None) => return None,
        };
        bucket(mid, self.display_step, BookSide::Bid).ok()
    }

    /// The lowest and highest occupied prices of both sides.
    pub(super) fn occupied_range(&self) -> Option<(Decimal, Decimal)> {
        let edges = [
            self.asks.first_key_value(),
            self.asks.last_key_value(),
            self.bids.first_key_value(),
            self.bids.last_key_value(),
        ];
        let prices = edges.into_iter().flatten().map(|(price, _)| *price);
        let low = prices.clone().min()?;
        let high = prices.max()?;
        Some((low, high))
    }

    fn side(&self, side: BookSide) -> &BTreeMap<Decimal, Level> {
        match side {
            BookSide::Ask => &self.asks,
            BookSide::Bid => &self.bids,
        }
    }
}

/// Lots and notional of the levels together; `None` on overflow.
fn total<'a>(mut levels: impl Iterator<Item = &'a Level>) -> Option<(Decimal, Decimal)> {
    levels.try_fold((Decimal::ZERO, Decimal::ZERO), |(lots, notional), level| {
        Some((
            lots.checked_add(level.lots)?,
            notional.checked_add(level.notional)?,
        ))
    })
}

/// An empty book for a cycle that is not ready or not running, or where
/// any asset lacks two-sided quotes. `compression` is at least 1.
pub(super) fn synthetic_book(cycle: &Cycle, compression: u32) -> Result<SyntheticBook, BookError> {
    if !cycle.is_ready || cycle.status != CycleStatus::Active {
        return Ok(SyntheticBook::default());
    }
    let formula = Formula::of(cycle)?;
    // Lots before quotes: a broken setup shows whatever the market.
    let mut has_lot = false;
    for &asset in formula.assets() {
        if let Some(lot) = &asset.synthetic_lot {
            validate_lot(asset, lot.size)?;
            has_lot = true;
        }
    }
    if !has_lot {
        return Err(BookError::NoLots);
    }
    let mut legs = Vec::new();
    let mut mids = HashMap::new();
    for &asset in formula.assets() {
        let ticker = asset.ticker.as_str();
        let lot = asset.synthetic_lot.as_ref().map(|lot| lot.size);
        let Some(book) = &asset.order_book else {
            return Ok(SyntheticBook::default());
        };
        let Some(mid) = mid_price(ticker, book)? else {
            return Ok(SyntheticBook::default());
        };
        mids.insert(ticker, mid);
        // Without a lot the asset is not traded: its mid prices the formula.
        if let Some(lot) = lot {
            legs.push((ticker, lot, book));
        }
    }
    let fixed_tick = formula.has_division();
    let mut base_tick = if fixed_tick {
        FIXED_DIVISION_TICK
    } else {
        Decimal::ZERO
    };
    let mut directed = Vec::new();
    for (ticker, lot, book) in legs {
        let increasing = formula
            .increasing(ticker, &mids)?
            .ok_or_else(|| BookError::NoDirection(ticker.to_owned()))?;
        // Without division: GCD of the legs' one-tick shifts.
        if !fixed_tick {
            base_tick = decimal_gcd(base_tick, formula.tick_shift(ticker, &mids)?)?;
        }
        directed.push(Leg {
            ticker,
            lot,
            book,
            increasing,
        });
    }
    if base_tick <= Decimal::ZERO {
        return Err(BookError::NoTick);
    }
    let compression = compression.max(1);
    let display_step = checked(base_tick.checked_mul(Decimal::from(compression)))?;
    let (asks, executable_ask) =
        synthetic_side(&formula, &directed, &mids, BookSide::Ask, display_step)?;
    let (bids, executable_bid) =
        synthetic_side(&formula, &directed, &mids, BookSide::Bid, display_step)?;
    Ok(SyntheticBook {
        asks,
        bids,
        executable_ask,
        executable_bid,
        base_tick,
        is_tick_fixed: fixed_tick,
        compression,
        display_step,
    })
}

/// Prices with the scale of the step: `0.10` for a step of `0.05`.
pub(super) fn format_price(price: Decimal, step: Decimal) -> String {
    let decimals = step.normalize().scale() as usize;
    format!("{price:.decimals$}")
}

fn validate_lot(asset: &Asset, lot: Decimal) -> Result<(), BookError> {
    let ticker = || asset.ticker.clone();
    if asset.step_size <= Decimal::ZERO || asset.tick_size <= Decimal::ZERO {
        return Err(BookError::InvalidSteps(ticker()));
    }
    if lot <= Decimal::ZERO {
        return Err(BookError::InvalidLot(ticker()));
    }
    if !checked(lot.checked_rem(asset.step_size))?.is_zero() {
        return Err(BookError::LotNotMultipleOfStep {
            ticker: ticker(),
            lot: lot.normalize(),
            step: asset.step_size.normalize(),
        });
    }
    Ok(())
}

/// `None` when a side has no positive quantity.
fn mid_price(ticker: &str, book: &OrderBook) -> Result<Option<Decimal>, BookError> {
    let ask = positive(&book.asks).next().map(|(price, _)| price);
    let bid = positive(&book.bids).next_back().map(|(price, _)| price);
    let (Some(ask), Some(bid)) = (ask, bid) else {
        return Ok(None);
    };
    if ask < bid {
        return Err(BookError::CrossedBook(ticker.to_owned()));
    }
    let sum = checked(ask.checked_add(bid))?;
    Ok(Some(checked(sum.checked_div(Decimal::TWO))?))
}

/// Ascending by price.
fn positive(
    levels: &BTreeMap<Decimal, Decimal>,
) -> impl DoubleEndedIterator<Item = (Decimal, Decimal)> + '_ {
    levels
        .iter()
        .filter(|(_, quantity)| **quantity > Decimal::ZERO)
        .map(|(price, quantity)| (*price, *quantity))
}

/// Mantissas aligned to one scale, then Euclid: no `f64`.
fn decimal_gcd(left: Decimal, right: Decimal) -> Result<Decimal, BookError> {
    let left = left.abs().normalize();
    let right = right.abs().normalize();
    let scale = left.scale().max(right.scale());
    let align = |value: Decimal| {
        10_i128
            .checked_pow(scale - value.scale())
            .and_then(|factor| value.mantissa().checked_mul(factor))
            .ok_or(BookError::Calculation)
    };
    let (mut a, mut b) = (align(left)?, align(right)?);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    Decimal::try_from_i128_with_scale(a, scale).map_err(|_| BookError::Calculation)
}

/// Ceiling for asks, floor for bids — mathematical, so negative prices too.
pub(super) fn bucket(price: Decimal, step: Decimal, side: BookSide) -> Result<Decimal, BookError> {
    if step <= Decimal::ZERO {
        return Err(BookError::NoTick);
    }
    let remainder = checked(price.checked_rem(step))?;
    let truncated = checked(price.checked_sub(remainder))?;
    match side {
        BookSide::Ask if remainder > Decimal::ZERO => checked(truncated.checked_add(step)),
        BookSide::Bid if remainder < Decimal::ZERO => checked(truncated.checked_sub(step)),
        _ => Ok(truncated),
    }
}

fn complete_lots(quantity: Decimal, lot: Decimal) -> Result<Decimal, BookError> {
    let remainder = checked(quantity.checked_rem(lot))?;
    checked(checked(quantity.checked_sub(remainder))?.checked_div(lot))
}

/// A leg with its execution direction.
struct Leg<'a> {
    ticker: &'a str,
    lot: Decimal,
    book: &'a OrderBook,
    increasing: bool,
}

/// One leg's liquidity on the side a synthetic `side` consumes, best first.
struct LegDepth<'a> {
    ticker: &'a str,
    lot: Decimal,
    increasing: bool,
    levels: Vec<(Decimal, Decimal)>,
    next: usize,
}

impl<'a> LegDepth<'a> {
    /// Buying the spread buys a rising leg (its asks) and sells a falling one
    /// (its bids); selling the spread the other way round.
    fn new(leg: &Leg<'a>, side: BookSide) -> Self {
        let uses_asks = (side == BookSide::Ask) == leg.increasing;
        let levels = if uses_asks {
            positive(&leg.book.asks).collect()
        } else {
            positive(&leg.book.bids).rev().collect()
        };
        Self {
            ticker: leg.ticker,
            lot: leg.lot,
            increasing: leg.increasing,
            levels,
            next: 0,
        }
    }

    /// The average price of `lots` more lots; `None` when the leg runs out.
    fn take_lots(&mut self, lots: Decimal) -> Result<Option<Decimal>, BookError> {
        let target = checked(lots.checked_mul(self.lot))?;
        let mut needed = target;
        let mut notional = Decimal::ZERO;
        while needed > Decimal::ZERO {
            let Some((price, available)) = self.levels.get_mut(self.next) else {
                return Ok(None);
            };
            let take = needed.min(*available);
            notional = checked(notional.checked_add(checked(price.checked_mul(take))?))?;
            needed = checked(needed.checked_sub(take))?;
            *available = checked(available.checked_sub(take))?;
            if available.is_zero() {
                self.next += 1;
            }
        }
        Ok(Some(checked(notional.checked_div(target))?))
    }

    /// The whole-lot counts around each of the leg's level ends, and the
    /// leg's whole lots in all; call before taking any.
    fn lot_marks(&self) -> Result<(BTreeSet<Decimal>, Decimal), BookError> {
        let mut marks = BTreeSet::new();
        let mut quantity = Decimal::ZERO;
        for (_, available) in &self.levels {
            quantity = checked(quantity.checked_add(*available))?;
            let lots = complete_lots(quantity, self.lot)?;
            if lots >= Decimal::ONE {
                marks.insert(lots);
            }
            marks.insert(checked(lots.checked_add(Decimal::ONE))?);
        }
        Ok((marks, complete_lots(quantity, self.lot)?))
    }
}

/// Lots are matched in batches split only at whole-lot boundaries around a
/// leg's price changes: a long run at the same leg prices is one step, and
/// a lot spanning several leg levels is priced by those fills alone.
/// `mids` holds every asset's mid price: a leg's gives way to its fills, an
/// asset without a lot keeps it at every depth.
/// Also gives the first batch's price: the batch is one lot, as the
/// marks start at 1.
fn synthetic_side(
    formula: &Formula<'_>,
    legs: &[Leg<'_>],
    mids: &HashMap<&str, Decimal>,
    side: BookSide,
    step: Decimal,
) -> Result<(BTreeMap<Decimal, Level>, Option<Decimal>), BookError> {
    let mut depths: Vec<LegDepth<'_>> = legs.iter().map(|leg| LegDepth::new(leg, side)).collect();
    let mut marks = BTreeSet::from([Decimal::ONE]);
    let mut capacity: Option<Decimal> = None;
    for depth in &depths {
        let (leg_marks, lots) = depth.lot_marks()?;
        marks.extend(leg_marks);
        capacity = Some(capacity.map_or(lots, |current| current.min(lots)));
    }
    let capacity = capacity.unwrap_or(Decimal::ZERO);
    let mut buckets = BTreeMap::new();
    let mut executable = None;
    let mut previous = Decimal::ZERO;
    let mut prices = mids.clone();
    for lots in marks.into_iter().take_while(|lots| *lots <= capacity) {
        let batch = checked(lots.checked_sub(previous))?;
        for depth in &mut depths {
            // Capacity is the smallest leg's whole lots: no leg runs out.
            let average = depth.take_lots(batch)?.ok_or(BookError::Calculation)?;
            prices.insert(depth.ticker, average);
        }
        for depth in &depths {
            if formula.increasing(depth.ticker, &prices)? != Some(depth.increasing) {
                return Err(BookError::DirectionChanges(depth.ticker.to_owned()));
            }
        }
        let price = formula.price(&prices)?;
        executable.get_or_insert(price);
        let level: &mut Level = buckets.entry(bucket(price, step, side)?).or_default();
        level.lots = checked(level.lots.checked_add(batch))?;
        level.notional = checked(
            level
                .notional
                .checked_add(checked(price.checked_mul(batch))?),
        )?;
        previous = lots;
    }
    Ok((buckets, executable))
}

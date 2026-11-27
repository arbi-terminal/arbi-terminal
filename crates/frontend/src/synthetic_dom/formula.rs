//! Everything the book asks about the cycle's formula and its assets. Some
//! answers are computed here until the backend provides them; callers do not
//! know which.

use std::collections::{BTreeSet, HashMap};

use backend::api::service::results::{Asset, Cycle};
use rust_decimal::Decimal;
use serde::Deserialize;

use super::book::{BookError, checked};

pub(super) struct Formula<'a> {
    expression: Expression,
    assets: Vec<&'a Asset>,
}

impl<'a> Formula<'a> {
    /// The cycle's formula and its assets: one per formula name, by name.
    pub(super) fn of(cycle: &'a Cycle) -> Result<Self, BookError> {
        let expression = Expression::of(cycle)?;
        let mut names = BTreeSet::new();
        expression.collect_names(&mut names);
        if names.is_empty() {
            return Err(BookError::NoTickers);
        }
        let assets = names
            .into_iter()
            .map(|name| only_asset(cycle, name))
            .collect::<Result<_, _>>()?;
        Ok(Self { expression, assets })
    }

    pub(super) fn assets(&self) -> &[&'a Asset] {
        &self.assets
    }

    /// Division anywhere, by a constant too: the book uses the fixed tick.
    pub(super) fn has_division(&self) -> bool {
        self.expression.contains_division()
    }

    /// The spread price at the assets' prices. The backend's `AST::eval`
    /// errors are untranslated text: map them to `Calculation`, never show them.
    pub(super) fn price(&self, at: &HashMap<&str, Decimal>) -> Result<Decimal, BookError> {
        let (price, _) = self.expression.value_and_slope(at, None)?;
        Ok(price)
    }

    /// Buying the spread buys this leg; `None` when the spread price does not
    /// depend on the leg's price.
    pub(super) fn increasing(
        &self,
        ticker: &str,
        at: &HashMap<&str, Decimal>,
    ) -> Result<Option<bool>, BookError> {
        let slope = self.slope(ticker, at)?;
        Ok((!slope.is_zero()).then_some(slope > Decimal::ZERO))
    }

    /// How far the spread price moves when the leg's price moves one tick.
    pub(super) fn tick_shift(
        &self,
        ticker: &str,
        at: &HashMap<&str, Decimal>,
    ) -> Result<Decimal, BookError> {
        let asset = self
            .assets
            .iter()
            .find(|asset| asset.ticker == ticker)
            .ok_or_else(|| BookError::UnknownTicker(ticker.to_owned()))?;
        let slope = self.slope(ticker, at)?;
        checked(slope.abs().checked_mul(asset.tick_size))
    }

    fn slope(&self, ticker: &str, at: &HashMap<&str, Decimal>) -> Result<Decimal, BookError> {
        let (_, slope) = self.expression.value_and_slope(at, Some(ticker))?;
        Ok(slope)
    }
}

fn only_asset<'a>(cycle: &'a Cycle, ticker: &str) -> Result<&'a Asset, BookError> {
    let mut matching = cycle.assets.iter().filter(|asset| asset.ticker == ticker);
    let asset = matching
        .next()
        .ok_or_else(|| BookError::UnknownTicker(ticker.to_owned()))?;
    if matching.next().is_some() {
        return Err(BookError::DuplicateTicker(ticker.to_owned()));
    }
    Ok(asset)
}

/// The backend's own tree type is private, so the formula is read through
/// its serialized form, which this mirrors.
#[derive(Debug, Deserialize)]
enum Expression {
    Placeholder(String),
    Number(Decimal),
    UnaryMinus(Box<Expression>),
    BinaryOperation {
        lhs: Box<Expression>,
        operator: Operator,
        rhs: Box<Expression>,
    },
}

#[derive(Debug, Deserialize)]
enum Operator {
    Add,
    Sub,
    Mul,
    Div,
}

impl Expression {
    fn of(cycle: &Cycle) -> Result<Self, BookError> {
        serde_json::to_value(&cycle.ast)
            .and_then(serde_json::from_value)
            .map_err(|_| BookError::UnreadableTradingSignalFormula)
    }

    fn collect_names<'a>(&'a self, names: &mut BTreeSet<&'a str>) {
        match self {
            Self::Placeholder(name) => {
                names.insert(name);
            }
            Self::Number(_) => {}
            Self::UnaryMinus(inner) => inner.collect_names(names),
            Self::BinaryOperation { lhs, rhs, .. } => {
                lhs.collect_names(names);
                rhs.collect_names(names);
            }
        }
    }

    fn contains_division(&self) -> bool {
        match self {
            Self::Placeholder(_) | Self::Number(_) => false,
            Self::UnaryMinus(inner) => inner.contains_division(),
            Self::BinaryOperation { lhs, operator, rhs } => {
                matches!(operator, Operator::Div)
                    || lhs.contains_division()
                    || rhs.contains_division()
            }
        }
    }

    /// The value at `prices` and its derivative by `ticker`'s price; zero
    /// derivative without a ticker.
    fn value_and_slope(
        &self,
        prices: &HashMap<&str, Decimal>,
        ticker: Option<&str>,
    ) -> Result<(Decimal, Decimal), BookError> {
        match self {
            Self::Placeholder(name) => {
                let price = prices
                    .get(name.as_str())
                    .ok_or_else(|| BookError::UnknownTicker(name.clone()))?;
                let slope = if ticker == Some(name.as_str()) {
                    Decimal::ONE
                } else {
                    Decimal::ZERO
                };
                Ok((*price, slope))
            }
            Self::Number(value) => Ok((*value, Decimal::ZERO)),
            Self::UnaryMinus(inner) => {
                let (value, slope) = inner.value_and_slope(prices, ticker)?;
                Ok((-value, -slope))
            }
            Self::BinaryOperation { lhs, operator, rhs } => {
                let (left, dl) = lhs.value_and_slope(prices, ticker)?;
                let (right, dr) = rhs.value_and_slope(prices, ticker)?;
                match operator {
                    Operator::Add => Ok((
                        checked(left.checked_add(right))?,
                        checked(dl.checked_add(dr))?,
                    )),
                    Operator::Sub => Ok((
                        checked(left.checked_sub(right))?,
                        checked(dl.checked_sub(dr))?,
                    )),
                    Operator::Mul => {
                        let first = checked(dl.checked_mul(right))?;
                        let second = checked(left.checked_mul(dr))?;
                        Ok((
                            checked(left.checked_mul(right))?,
                            checked(first.checked_add(second))?,
                        ))
                    }
                    // (l / r)' = (l' − (l / r) · r') / r
                    Operator::Div => {
                        let value = checked(left.checked_div(right))?;
                        let second = checked(value.checked_mul(dr))?;
                        let numerator = checked(dl.checked_sub(second))?;
                        Ok((value, checked(numerator.checked_div(right))?))
                    }
                }
            }
        }
    }
}

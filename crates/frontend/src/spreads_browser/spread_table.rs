use std::{cmp::Ordering, collections::HashMap, rc::Rc};

use backend::api::si::results::Spread;
use rust_decimal::Decimal;

use super::{
    display_settings::{DisplaySettings, NAME_FIELD, ValueColumn},
    sort::{Direction, Sort},
    spread_status::SpreadStatus,
};

/// A collection's spreads as the panel shows them: visible columns and one
/// row per spread.
#[derive(Default)]
pub(super) struct SpreadTable {
    pub(super) columns: Rc<[ValueColumn]>,
    /// The collection's, until the user chooses.
    pub(super) default_sort: Option<Sort>,
    pub(super) rows: Vec<SpreadRow>,
}

#[derive(Clone)]
pub(super) struct SpreadRow {
    /// `Rc`: `Spread` is not `Clone`, and sorting copies the rows.
    pub(super) spread: Rc<Spread>,
    pub(super) status: SpreadStatus,
    pub(super) is_ready_to_trade: bool,
}

impl SpreadRow {
    /// The live value, else the loaded one.
    pub(super) fn value(
        &self,
        live_variables: Option<&HashMap<String, Decimal>>,
        field: &str,
    ) -> Option<Decimal> {
        live_variables
            .and_then(|variables| variables.get(field))
            .or_else(|| self.spread.variables.get(field))
            .copied()
    }
}

impl SpreadTable {
    pub(super) fn new(display_settings: &str, spreads: Vec<Spread>) -> Self {
        let DisplaySettings { columns, sort } = DisplaySettings::new(
            display_settings,
            spreads
                .iter()
                .flat_map(|spread| spread.variable_names.iter().map(String::as_str)),
        );
        let rows = spreads
            .into_iter()
            .map(|spread| SpreadRow {
                status: SpreadStatus::new(&spread.status, spread.is_ready),
                is_ready_to_trade: is_ready_to_trade(&spread),
                spread: Rc::new(spread),
            })
            .collect();
        Self {
            columns: columns.into(),
            default_sort: sort,
            rows,
        }
    }

    pub(super) fn column(&self, field: &str) -> Option<&ValueColumn> {
        self.columns.iter().find(|column| column.field == field)
    }

    /// The ready to trade row nearest to `row_ix`: onward in the direction from
    /// `from`, else back. `None` if no row is ready.
    pub(super) fn nearest_ready_ix(&self, from: Option<usize>, row_ix: usize) -> Option<usize> {
        let is_ready = |ix: &usize| self.rows.get(*ix).is_some_and(|row| row.is_ready_to_trade);
        let below = || (row_ix..self.rows.len()).find(is_ready);
        let above = || (0..row_ix).rev().find(is_ready);
        if from.is_none_or(|from| row_ix > from) {
            below().or_else(above)
        } else {
            above().or_else(below)
        }
    }

    /// The same table with its rows by `sort`, equal ones by name; without it,
    /// by name. Rows without a value go last in both directions.
    pub(super) fn sorted(
        &self,
        sort: Option<&Sort>,
        value: impl Fn(&SpreadRow, &str) -> Option<Decimal>,
    ) -> Self {
        let mut rows = self.rows.clone();
        rows.sort_by(|a, b| a.spread.name.cmp(&b.spread.name));
        match sort {
            None => {}
            Some(Sort { field, direction }) if field == NAME_FIELD => {
                rows.sort_by(|a, b| direction.apply(a.spread.name.cmp(&b.spread.name)));
            }
            Some(Sort { field, direction }) => {
                // Stable: equal values stay by name.
                rows.sort_by(|a, b| compare(value(a, field), value(b, field), *direction));
            }
        }
        Self {
            columns: self.columns.clone(),
            default_sort: self.default_sort.clone(),
            rows,
        }
    }
}

/// It has a trading signal formula and an asset with a lot above zero. Looser
/// than what starting a cycle takes.
fn is_ready_to_trade(spread: &Spread) -> bool {
    let has_formula = spread
        .trading_signal_formula
        .as_deref()
        .is_some_and(|formula| !formula.trim().is_empty());
    let has_lot = spread.assets.iter().any(|asset| {
        asset
            .synthetic_lot
            .as_ref()
            .is_some_and(|lot| lot.size > Decimal::ZERO)
    });
    has_formula && has_lot
}

fn compare(a: Option<Decimal>, b: Option<Decimal>, direction: Direction) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => direction.apply(a.cmp(&b)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

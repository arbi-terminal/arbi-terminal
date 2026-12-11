use backend::api::{service::results::Cycle, si::results::Spread};
use rust_decimal::Decimal;

/// One asset's part of a synthetic lot.
#[derive(PartialEq)]
pub(super) struct LotRow {
    pub(super) ticker: String,
    pub(super) is_direct: bool,
    pub(super) size: Decimal,
}

/// The spread's assets that have a lot, by ticker.
pub(super) fn spread_lot(spread: &Spread) -> Vec<LotRow> {
    by_ticker(spread.assets.iter().filter_map(|asset| {
        let lot = asset.synthetic_lot.as_ref()?;
        Some(LotRow {
            ticker: asset.ticker.clone(),
            is_direct: lot.is_direct,
            size: lot.size,
        })
    }))
}

/// The cycle's assets that have a lot, by ticker.
pub(super) fn cycle_lot(cycle: &Cycle) -> Vec<LotRow> {
    by_ticker(cycle.assets.iter().filter_map(|asset| {
        let lot = asset.synthetic_lot.as_ref()?;
        Some(LotRow {
            ticker: asset.ticker.clone(),
            is_direct: lot.is_direct,
            size: lot.size,
        })
    }))
}

/// The backend gives assets in no order. A ticker occurs once in a lot, so
/// two lots by ticker are equal exactly when they hold the same rows.
fn by_ticker(rows: impl Iterator<Item = LotRow>) -> Vec<LotRow> {
    let mut rows: Vec<LotRow> = rows.collect();
    rows.sort_by(|a, b| a.ticker.cmp(&b.ticker));
    rows
}

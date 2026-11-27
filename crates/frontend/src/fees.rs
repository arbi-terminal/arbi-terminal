//! Trading fees by kind of asset: defaults in code, the user's changes kept
//! in the settings. Rates are fractions of the traded amount (0.00462 % is
//! 0.0000462), fixes are per unit.

use std::collections::BTreeMap;

use backend::api::{
    FeeType,
    service::commands::Fee,
    si::results::{Asset, VariantSpecific},
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::{BackendAPI, persistence};

const FEES_KEY: &str = "fees";

const fn fraction(units: u32, scale: u32) -> Decimal {
    Decimal::from_parts(units, 0, 0, false, scale)
}

const FUTURES_FIX: Decimal = fraction(45, 2);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum FeeRow {
    FuturesCurrency,
    FuturesIndex,
    FuturesStock,
    FuturesCommodity,
    FuturesStockPerp,
    FuturesDigital,
    Stock,
}

/// In the order of the table's columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum FeeField {
    TakerRate,
    TakerFix,
    MakerRate,
    MakerFix,
}

impl FeeField {
    pub(crate) const ALL: [Self; 4] = [
        Self::TakerRate,
        Self::TakerFix,
        Self::MakerRate,
        Self::MakerFix,
    ];

    pub(crate) fn is_rate(self) -> bool {
        matches!(self, Self::TakerRate | Self::MakerRate)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Fees {
    pub(crate) maker: Fee,
    pub(crate) taker: Fee,
}

impl FeeRow {
    /// The settings page lists the rows in this order.
    pub(crate) const ALL: [Self; 7] = [
        Self::FuturesCurrency,
        Self::FuturesIndex,
        Self::FuturesStock,
        Self::FuturesCommodity,
        Self::FuturesStockPerp,
        Self::FuturesDigital,
        Self::Stock,
    ];

    /// `None` for an asset the table has no row for: `PERCENTAGE`, crypto,
    /// anything off MOEX.
    pub(crate) fn of(asset: &Asset) -> Option<Self> {
        match &asset.variant_specific {
            VariantSpecific::MoexFutures { fee_type, .. }
            | VariantSpecific::MoexFuturesStock { fee_type, .. }
            | VariantSpecific::MoexPerpetual { fee_type, .. } => match fee_type {
                FeeType::Currency => Some(Self::FuturesCurrency),
                FeeType::Index => Some(Self::FuturesIndex),
                FeeType::Stock => Some(Self::FuturesStock),
                FeeType::Commodity => Some(Self::FuturesCommodity),
                FeeType::StockPerp => Some(Self::FuturesStockPerp),
                FeeType::Digital => Some(Self::FuturesDigital),
                FeeType::Percentage => None,
            },
            VariantSpecific::Instrument { .. }
                if asset.ticker.starts_with("MOEX:") || asset.trade_ticker.ends_with("@MISX") =>
            {
                Some(Self::Stock)
            }
            _ => None,
        }
    }

    pub(crate) fn default_fees(self) -> Fees {
        match self {
            Self::FuturesCurrency => futures(fraction(462, 7)),
            Self::FuturesIndex => futures(fraction(66, 6)),
            Self::FuturesStock => futures(fraction(198, 6)),
            Self::FuturesCommodity => futures(fraction(132, 6)),
            Self::FuturesStockPerp => futures(fraction(3, 4)),
            Self::FuturesDigital => futures(fraction(4, 4)),
            Self::Stock => Fees {
                maker: Fee {
                    fix_per_unit: Decimal::ZERO,
                    rate_per_unit: fraction(3, 4),
                },
                taker: Fee {
                    fix_per_unit: Decimal::ZERO,
                    rate_per_unit: fraction(6, 4),
                },
            },
        }
    }
}

fn futures(taker_rate: Decimal) -> Fees {
    Fees {
        maker: Fee {
            fix_per_unit: FUTURES_FIX,
            rate_per_unit: Decimal::ZERO,
        },
        taker: Fee {
            fix_per_unit: FUTURES_FIX,
            rate_per_unit: taker_rate,
        },
    }
}

impl Fees {
    pub(crate) fn get(&self, field: FeeField) -> Decimal {
        match field {
            FeeField::TakerRate => self.taker.rate_per_unit,
            FeeField::TakerFix => self.taker.fix_per_unit,
            FeeField::MakerRate => self.maker.rate_per_unit,
            FeeField::MakerFix => self.maker.fix_per_unit,
        }
    }

    fn set(&mut self, field: FeeField, value: Decimal) {
        let slot = match field {
            FeeField::TakerRate => &mut self.taker.rate_per_unit,
            FeeField::TakerFix => &mut self.taker.fix_per_unit,
            FeeField::MakerRate => &mut self.maker.rate_per_unit,
            FeeField::MakerFix => &mut self.maker.fix_per_unit,
        };
        *slot = value;
    }
}

/// For an asset the table has no row for.
pub(crate) fn no_fees() -> Fees {
    let zero = || Fee {
        fix_per_unit: Decimal::ZERO,
        rate_per_unit: Decimal::ZERO,
    };
    Fees {
        maker: zero(),
        taker: zero(),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct RowChanges {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    taker_rate: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    taker_fix: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    maker_rate: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    maker_fix: Option<Decimal>,
}

impl RowChanges {
    fn get(&self, field: FeeField) -> Option<Decimal> {
        match field {
            FeeField::TakerRate => self.taker_rate,
            FeeField::TakerFix => self.taker_fix,
            FeeField::MakerRate => self.maker_rate,
            FeeField::MakerFix => self.maker_fix,
        }
    }

    fn slot(&mut self, field: FeeField) -> &mut Option<Decimal> {
        match field {
            FeeField::TakerRate => &mut self.taker_rate,
            FeeField::TakerFix => &mut self.taker_fix,
            FeeField::MakerRate => &mut self.maker_rate,
            FeeField::MakerFix => &mut self.maker_fix,
        }
    }

    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// The fields the user changed. A value equal to the default is not kept, so
/// a later default in code reaches every field the user left alone.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(crate) struct FeeChanges(BTreeMap<FeeRow, RowChanges>);

impl FeeChanges {
    /// The row's defaults with the user's changes over them.
    pub(crate) fn fees(&self, row: FeeRow) -> Fees {
        let mut fees = row.default_fees();
        if let Some(changes) = self.0.get(&row) {
            for field in FeeField::ALL {
                if let Some(value) = changes.get(field) {
                    fees.set(field, value);
                }
            }
        }
        fees
    }

    pub(crate) fn set(&mut self, row: FeeRow, field: FeeField, value: Decimal) {
        let changed = (value != row.default_fees().get(field)).then_some(value.normalize());
        let changes = self.0.entry(row).or_default();
        *changes.slot(field) = changed;
        if changes.is_empty() {
            self.0.remove(&row);
        }
    }

    pub(crate) fn reset(&mut self, row: FeeRow) {
        self.0.remove(&row);
    }

    pub(crate) fn is_changed(&self, row: FeeRow) -> bool {
        self.0.contains_key(&row)
    }
}

/// No changes when nothing is saved or the saved value is unreadable. A row
/// this build does not know is skipped, not the whole table; what equals the
/// defaults now is dropped.
pub(crate) async fn load(backend_api: &BackendAPI) -> FeeChanges {
    let saved: BTreeMap<String, RowChanges> = persistence::load(backend_api, FEES_KEY)
        .await
        .unwrap_or_default();
    let mut changes = FeeChanges::default();
    for (name, row_changes) in saved {
        let Ok(row) = serde_json::from_value::<FeeRow>(serde_json::Value::String(name)) else {
            warn!("saved fee row unknown, skipped");
            continue;
        };
        for field in FeeField::ALL {
            if let Some(value) = row_changes.get(field) {
                changes.set(row, field, value);
            }
        }
    }
    changes
}

/// A failed save is only logged.
pub(crate) async fn save(backend_api: &BackendAPI, changes: &FeeChanges) {
    persistence::save(backend_api, FEES_KEY, changes).await;
}

use backend::api::{
    TradeDirection,
    service::commands::{AssetDescription, Create, OrderDescription, SyntheticLot},
    si::results::{Asset, Spread, VariantSpecific},
};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::fees::{FeeChanges, FeeRow, no_fees};

/// Why a spread cannot be traded as it is described.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum NotTradable {
    NoTradingSignalFormula,
    /// The asset's kind carries no lot and price steps.
    NoTradingSteps {
        ticker: String,
    },
    /// The asset has no ticker to trade it by.
    NoTradeTicker {
        ticker: String,
    },
    /// A step or the spread lot that cannot be traded.
    InvalidLot {
        ticker: String,
    },
    /// No asset of the trading signal formula has a spread lot.
    NoTradingAssets,
}

/// The command that starts a cycle of the spread on the account. Its name is
/// the spread's; the cycle's number is the backend's to give.
pub(super) fn create(
    spread: &Spread,
    account_id: &str,
    direction: TradeDirection,
    orders: Vec<OrderDescription>,
    fee_changes: &FeeChanges,
    opening_qty_limit: u32,
) -> Result<Create, NotTradable> {
    Ok(Create {
        id: Uuid::new_v4(),
        name: spread.name.clone(),
        spread_id: spread.id,
        direction,
        trading_signal_formula: trading_signal_formula(spread)?,
        opening_qty_limit: Decimal::from(opening_qty_limit),
        asset_descriptions: trading_signal_assets(spread)?
            .into_iter()
            .map(|asset| asset.description(account_id, fee_changes))
            .collect(),
        order_descriptions: orders,
    })
}

/// Checked when the form opens: an untradable spread is told before any typing.
pub(super) fn tradable(spread: &Spread) -> Result<(), NotTradable> {
    trading_signal_formula(spread)?;
    trading_signal_assets(spread)?;
    Ok(())
}

fn trading_signal_formula(spread: &Spread) -> Result<String, NotTradable> {
    spread
        .trading_signal_formula
        .as_deref()
        .filter(|formula| !formula.trim().is_empty())
        .map(str::to_owned)
        .ok_or(NotTradable::NoTradingSignalFormula)
}

/// An asset of the trading signal formula with its lot and price steps.
struct TradingSignalAsset<'a> {
    asset: &'a Asset,
    step_size: Decimal,
    tick_size: Decimal,
}

impl TradingSignalAsset<'_> {
    fn description(&self, account_id: &str, fee_changes: &FeeChanges) -> AssetDescription {
        AssetDescription {
            account_id: account_id.to_owned(),
            ticker: self.asset.ticker.clone(),
            trade_ticker: self.asset.trade_ticker.clone(),
            step_size: self.step_size,
            tick_size: self.tick_size,
            tick_step_price_in_variation_margin_currency: tick_step_price(self.asset),
            synthetic_lot: self.asset.synthetic_lot.as_ref().map(|lot| {
                let fees =
                    FeeRow::of(self.asset).map_or_else(no_fees, |row| fee_changes.fees(row));
                SyntheticLot {
                    size: lot.size,
                    is_direct: lot.is_direct,
                    maker_fee: fees.maker,
                    taker_fee: fees.taker,
                }
            }),
        }
    }
}

fn tick_step_price(asset: &Asset) -> Option<Decimal> {
    match &asset.variant_specific {
        VariantSpecific::MoexFutures {
            tick_step_price_in_variation_margin_currency,
            ..
        }
        | VariantSpecific::MoexFuturesStock {
            tick_step_price_in_variation_margin_currency,
            ..
        }
        | VariantSpecific::MoexPerpetual {
            tick_step_price_in_variation_margin_currency,
            ..
        } => Some(*tick_step_price_in_variation_margin_currency),
        _ => None,
    }
}

/// Every asset of the trading signal formula goes into the cycle. One with a
/// lot is traded: its lot is above zero and a multiple of its lot step. One
/// without a lot only prices the formula, so its steps may be missing.
fn trading_signal_assets(spread: &Spread) -> Result<Vec<TradingSignalAsset<'_>>, NotTradable> {
    let mut assets = Vec::new();
    for asset in spread
        .assets
        .iter()
        .filter(|asset| asset.is_in_trading_signal_formula)
    {
        if asset.trade_ticker.trim().is_empty() {
            return Err(NotTradable::NoTradeTicker {
                ticker: asset.ticker.clone(),
            });
        }
        let (step_size, tick_size) = match &asset.synthetic_lot {
            Some(lot) => {
                let (step_size, tick_size) = steps(asset)?;
                if step_size <= Decimal::ZERO
                    || tick_size <= Decimal::ZERO
                    || lot.size <= Decimal::ZERO
                    || lot.size.checked_rem(step_size) != Some(Decimal::ZERO)
                {
                    return Err(NotTradable::InvalidLot {
                        ticker: asset.ticker.clone(),
                    });
                }
                (step_size, tick_size)
            }
            None => steps(asset).unwrap_or_default(),
        };
        assets.push(TradingSignalAsset {
            asset,
            step_size,
            tick_size,
        });
    }
    if !assets
        .iter()
        .any(|asset| asset.asset.synthetic_lot.is_some())
    {
        return Err(NotTradable::NoTradingAssets);
    }
    Ok(assets)
}

/// The lot step and the price step; a currency's lot step is its lot size.
fn steps(asset: &Asset) -> Result<(Decimal, Decimal), NotTradable> {
    match &asset.variant_specific {
        VariantSpecific::Futures {
            step_size,
            tick_size,
            ..
        }
        | VariantSpecific::MoexFutures {
            step_size,
            tick_size,
            ..
        }
        | VariantSpecific::MoexFuturesStock {
            step_size,
            tick_size,
            ..
        }
        | VariantSpecific::Perpetual {
            step_size,
            tick_size,
            ..
        }
        | VariantSpecific::MoexPerpetual {
            step_size,
            tick_size,
            ..
        }
        | VariantSpecific::Instrument {
            step_size,
            tick_size,
            ..
        }
        | VariantSpecific::CryptoPerpetual {
            step_size,
            tick_size,
            ..
        }
        | VariantSpecific::CryptoSpot {
            step_size,
            tick_size,
            ..
        }
        | VariantSpecific::CryptoOtc {
            step_size,
            tick_size,
            ..
        } => Ok((*step_size, *tick_size)),
        VariantSpecific::Currency {
            lot_size,
            tick_size,
            ..
        } => Ok((*lot_size, *tick_size)),
        _ => Err(NotTradable::NoTradingSteps {
            ticker: asset.ticker.clone(),
        }),
    }
}

use backend::api::{
    TradeDirection,
    service::{
        commands::{Create, OrderDescription},
        results::Cycle,
    },
};
use rust_decimal::Decimal;

/// An asset's part of one spread lot. Assets without one only price the formula.
pub(super) struct Lot {
    pub(super) ticker: String,
    pub(super) size: Decimal,
    pub(super) is_direct: bool,
}

/// What an order buys or sells of one asset.
pub(super) struct Leg {
    pub(super) ticker: String,
    pub(super) side: TradeDirection,
    pub(super) qty: Decimal,
}

pub(super) fn lots_of_create(command: &Create) -> Vec<Lot> {
    command
        .asset_descriptions
        .iter()
        .filter_map(|asset| {
            let lot = asset.synthetic_lot.as_ref()?;
            Some(Lot {
                ticker: asset.ticker.clone(),
                size: lot.size,
                is_direct: lot.is_direct,
            })
        })
        .collect()
}

pub(super) fn lots_of_cycle(cycle: &Cycle) -> Vec<Lot> {
    cycle
        .assets
        .iter()
        .filter_map(|asset| {
            let lot = asset.synthetic_lot.as_ref()?;
            Some(Lot {
                ticker: asset.ticker.clone(),
                size: lot.size,
                is_direct: lot.is_direct,
            })
        })
        .collect()
}

/// An entry as the user is asked about it.
pub(super) struct Opening {
    /// The cycle's.
    pub(super) direction: TradeDirection,
    pub(super) level: Decimal,
    pub(super) legs: Vec<Leg>,
}

impl Opening {
    /// `None` when a leg's quantity is beyond `Decimal`.
    pub(super) fn new(
        direction: TradeDirection,
        order: OrderDescription,
        lots: &[Lot],
    ) -> Option<Self> {
        let legs = lots
            .iter()
            .map(|lot| {
                Some(Leg {
                    ticker: lot.ticker.clone(),
                    side: if lot.is_direct {
                        direction
                    } else {
                        opposite(direction)
                    },
                    qty: order.qty.checked_mul(lot.size)?,
                })
            })
            .collect::<Option<Vec<Leg>>>()?;
        Some(Self {
            direction,
            level: order.price,
            legs,
        })
    }
}

fn opposite(direction: TradeDirection) -> TradeDirection {
    match direction {
        TradeDirection::Buy => TradeDirection::Sell,
        TradeDirection::Sell => TradeDirection::Buy,
    }
}

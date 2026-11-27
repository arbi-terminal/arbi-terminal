use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use uuid::Uuid;

use crate::shared::common::{
    CycleStatus, ExecutingLegStatus, OrderKind, OrderStatus, Side, SyntheticOrderStatus,
    TradeDirection,
};
use crate::shared::{
    ast::AST,
    grammar::ASTParser,
    lexer::Lexer,
    tokens::{LexicalError, Token},
};

const MAX_TIME_GAP_IN_MILLIS: i64 = 300_000;
const PERSISTENCE_INTERVAL_IN_MILLIS: i64 = 300_000;
const EVENT_INTERVAL_IN_MILLIS: i64 = 250;

#[derive(Debug, Deserialize, Serialize)]
pub struct Cycle {
    pub id: Uuid,
    pub spread_id: Uuid,
    pub name: String,
    pub direction: TradeDirection,
    pub trading_signal_formula: String,
    pub opening_qty_limit: Decimal,
    pub assets: HashMap<String, Asset>,
    pub is_ready: bool,
    pub status: CycleStatus,
    pub groups: HashMap<Uuid, Group>,
    pub open_pnl: Option<Decimal>,
    pub closed_pnl: Option<Decimal>,
    pub active_lot: Option<ExecutingLot>,
    pub ast: AST,
    pub is_persistence_needed: bool,
    next_persistence_timestamp: DateTime<Utc>,
    pub is_event_needed: bool,
    next_event_timestamp: DateTime<Utc>,
    pub created: DateTime<Utc>,
}

#[derive(Debug, thiserror::Error)]
pub enum CycleError {
    #[error("invalid trade formula: {source}")]
    InvalidFormula {
        source: lalrpop_util::ParseError<usize, Token, LexicalError>,
    },

    #[error("at least one synthetic lot size must be positive")]
    NoPositiveSyntheticLot,

    #[error("asset {trade_ticker} is not active on account {account_id}")]
    AssetNotActive {
        account_id: String,
        trade_ticker: String,
    },

    #[error(
        "invalid group quantities: opening {opening_qty}, take profit {take_profit_qty}, stop loss {stop_loss_qty}"
    )]
    InvalidGroupQuantity {
        opening_qty: Decimal,
        take_profit_qty: Decimal,
        stop_loss_qty: Decimal,
    },

    #[error("opening quantity exceeds the cycle limit of {opening_qty_limit}")]
    OpeningQtyLimitExceeded { opening_qty_limit: Decimal },

    #[error("order quantity {qty} must exceed filled quantity {filled_qty}")]
    InvalidOrderQuantity { qty: Decimal, filled_qty: Decimal },

    #[error(
        "synthetic lot size {size} must be positive and a multiple of positive step size {step_size}"
    )]
    InvalidSyntheticLotSize { size: Decimal, step_size: Decimal },

    #[error("operation is not allowed for cycle status {status}")]
    InvalidCycleStatus { status: CycleStatus },

    #[error("group {group_id} not found")]
    GroupNotFound { group_id: Uuid },

    #[error("order {order_id} not found")]
    OrderNotFound { order_id: Uuid },

    #[error("order {order_id} status is {status}, expected Waiting")]
    InvalidOrderStatus {
        order_id: Uuid,
        status: SyntheticOrderStatus,
    },

    #[error("order {order_id} kind is {actual:?}, expected {expected:?}")]
    OrderKindMismatch {
        order_id: Uuid,
        expected: OrderKind,
        actual: OrderKind,
    },

    #[error("asset with trade ticker {trade_ticker} not found")]
    AssetNotFound { trade_ticker: String },

    #[error("no executing lot")]
    NoExecutingLot,

    #[error("leg {trade_ticker} not found")]
    LegNotFound { trade_ticker: String },

    #[error("leg {trade_ticker} status is {status}, expected New")]
    InvalidLegStatus {
        trade_ticker: String,
        status: ExecutingLegStatus,
    },

    #[error("leg {trade_ticker} order id is {expected:?}, received {actual}")]
    OrderIdMismatch {
        trade_ticker: String,
        expected: Option<String>,
        actual: String,
    },

    #[error("trade {trade_id} already accounted for")]
    TradeAlreadyAccounted { trade_id: String },
}

impl Cycle {
    fn validate_cycle_qty(
        opening_qty: Decimal,
        opening_qty_limit: Decimal,
    ) -> Result<(), CycleError> {
        if opening_qty <= opening_qty_limit {
            Ok(())
        } else {
            Err(CycleError::OpeningQtyLimitExceeded { opening_qty_limit })
        }
    }

    fn validate_group_qty(
        opening_qty: Decimal,
        take_profit_qty: Decimal,
        stop_loss_qty: Decimal,
    ) -> Result<(), CycleError> {
        if opening_qty > Decimal::ZERO
            && opening_qty >= take_profit_qty
            && opening_qty >= stop_loss_qty
        {
            Ok(())
        } else {
            Err(CycleError::InvalidGroupQuantity {
                opening_qty,
                take_profit_qty,
                stop_loss_qty,
            })
        }
    }

    fn validate_order_qty(qty: Decimal, filled_qty: Decimal) -> Result<(), CycleError> {
        if qty > filled_qty {
            Ok(())
        } else {
            Err(CycleError::InvalidOrderQuantity { qty, filled_qty })
        }
    }

    fn validate_synthetic_lot_size(size: Decimal, step_size: Decimal) -> Result<(), CycleError> {
        if size > Decimal::ZERO
            && step_size > Decimal::ZERO
            && size.checked_rem(step_size) == Some(Decimal::ZERO)
        {
            Ok(())
        } else {
            Err(CycleError::InvalidSyntheticLotSize { size, step_size })
        }
    }

    fn next_group_number<'a>(groups: impl Iterator<Item = &'a Group>) -> Option<u64> {
        groups
            .filter_map(|group| group.number)
            .max()
            .unwrap_or(0)
            .checked_add(1)
    }

    fn next_order_number<'a>(
        orders: impl Iterator<Item = &'a Order>,
        order_kind: OrderKind,
    ) -> Option<u64> {
        orders
            .filter(|order| order.order_kind == order_kind)
            .filter_map(|order| order.number)
            .max()
            .unwrap_or(0)
            .checked_add(1)
    }

    pub fn create(
        id: Uuid,
        spread_id: Uuid,
        name: &str,
        direction: TradeDirection,
        trading_signal_formula: &str,
        opening_qty_limit: Decimal,
        asset_descriptions: &[AssetDescription],
        order_descriptions: &[OrderDescription],
    ) -> Result<Self, CycleError> {
        let ast = ASTParser::new()
            .parse(Lexer::new(trading_signal_formula))
            .map_err(|source| CycleError::InvalidFormula { source })?;

        if !asset_descriptions.iter().any(|a| a.synthetic_lot.is_some()) {
            return Err(CycleError::NoPositiveSyntheticLot);
        }

        let mut assets = HashMap::new();

        for a in asset_descriptions {
            if !a.is_active {
                return Err(CycleError::AssetNotActive {
                    account_id: a.account_id.clone(),
                    trade_ticker: a.trade_ticker.clone(),
                });
            }
            let asset = Asset {
                account_id: a.account_id.clone(),
                ticker: a.ticker.clone(),
                trade_ticker: a.trade_ticker.clone(),
                step_size: a.step_size,
                tick_size: a.tick_size,
                tick_step_price_in_variation_margin_currency: a
                    .tick_step_price_in_variation_margin_currency,
                synthetic_lot: a.synthetic_lot.clone(),
                is_active: a.is_active,
                schedule_intervals: a.schedule_intervals.clone(),
                order_book: None,
            };

            if let Some(lot) = &a.synthetic_lot {
                Self::validate_synthetic_lot_size(lot.size, a.step_size)?;
            }

            assets.insert(a.trade_ticker.to_owned(), asset);
        }

        let mut orders = HashMap::new();
        for o in order_descriptions {
            let id = Uuid::new_v4();
            let number = Self::next_order_number(orders.values(), o.order_kind);

            orders.insert(
                id,
                Order {
                    id,
                    number,
                    order_kind: o.order_kind,
                    qty: o.qty,
                    price: o.price,
                    status: SyntheticOrderStatus::Waiting,
                    filled_qty: Decimal::ZERO,
                    avg_fill_spread: None,
                    filled_amount: Some(Decimal::ZERO),
                    fill_fees: Some(Decimal::ZERO),
                },
            );
        }

        for o in orders.values() {
            Self::validate_order_qty(o.qty, o.filled_qty)?;
        }

        let opening_qty = orders
            .iter()
            .filter(|(_, o)| o.order_kind == OrderKind::Open)
            .map(|(_, o)| o.qty)
            .sum::<Decimal>();

        let take_profit_qty = orders
            .iter()
            .filter(|(_, o)| o.order_kind == OrderKind::TakeProfit)
            .map(|(_, o)| o.qty)
            .sum::<Decimal>();

        let stop_loss_qty = orders
            .iter()
            .filter(|(_, o)| o.order_kind == OrderKind::StopLoss)
            .map(|(_, o)| o.qty)
            .sum::<Decimal>();

        Self::validate_group_qty(opening_qty, take_profit_qty, stop_loss_qty)?;
        Self::validate_cycle_qty(opening_qty, opening_qty_limit)?;

        let group_id = Uuid::new_v4();
        let mut groups = HashMap::new();
        let number = Self::next_group_number(groups.values());
        let group = Group {
            id: group_id,
            number,
            orders,
            opening_qty,
            opening_filled_qty: dec!(0),
            take_profit_qty,
            take_profit_filled_qty: dec!(0),
            stop_loss_qty,
            stop_loss_filled_qty: dec!(0),
            open_pnl: Some(Decimal::ZERO),
            closed_pnl: Some(Decimal::ZERO),
        };

        groups.insert(group_id, group);

        let now = Utc::now();

        Ok(Self {
            id,
            spread_id,
            name: name.into(),
            direction,
            trading_signal_formula: trading_signal_formula.into(),
            opening_qty_limit,
            assets,
            is_ready: false,
            status: CycleStatus::Active,
            groups,
            open_pnl: Some(Decimal::ZERO),
            closed_pnl: Some(Decimal::ZERO),
            active_lot: None,
            ast,
            is_persistence_needed: true,
            next_persistence_timestamp: now
                + Duration::milliseconds(PERSISTENCE_INTERVAL_IN_MILLIS),
            is_event_needed: true,
            next_event_timestamp: now + Duration::milliseconds(EVENT_INTERVAL_IN_MILLIS),
            created: now,
        })
    }

    pub fn add_orders(
        &mut self,
        group_id: Uuid,
        order_descriptions: &[OrderDescription],
    ) -> Result<(), CycleError> {
        if self.status != CycleStatus::Active {
            return Err(CycleError::InvalidCycleStatus {
                status: self.status,
            });
        }

        let cycle_opening_qty = self
            .groups
            .values()
            .map(|group| group.opening_qty)
            .sum::<Decimal>();

        let group = self
            .groups
            .get_mut(&group_id)
            .ok_or(CycleError::GroupNotFound { group_id })?;

        let mut orders = HashMap::new();
        for o in order_descriptions {
            let id = Uuid::new_v4();
            let number =
                Self::next_order_number(group.orders.values().chain(orders.values()), o.order_kind);
            orders.insert(
                id,
                Order {
                    id,
                    number,
                    order_kind: o.order_kind,
                    qty: o.qty,
                    price: o.price,
                    status: SyntheticOrderStatus::Waiting,
                    filled_qty: Decimal::ZERO,
                    avg_fill_spread: None,
                    filled_amount: Some(Decimal::ZERO),
                    fill_fees: Some(Decimal::ZERO),
                },
            );
        }

        for o in orders.values() {
            Self::validate_order_qty(o.qty, o.filled_qty)?;
        }

        let opening_qty = group.opening_qty
            + orders
                .iter()
                .filter(|(_, o)| o.order_kind == OrderKind::Open)
                .map(|(_, o)| o.qty)
                .sum::<Decimal>();

        let take_profit_qty = group.take_profit_qty
            + orders
                .iter()
                .filter(|(_, o)| o.order_kind == OrderKind::TakeProfit)
                .map(|(_, o)| o.qty)
                .sum::<Decimal>();

        let stop_loss_qty = group.stop_loss_qty
            + orders
                .iter()
                .filter(|(_, o)| o.order_kind == OrderKind::StopLoss)
                .map(|(_, o)| o.qty)
                .sum::<Decimal>();

        Self::validate_group_qty(opening_qty, take_profit_qty, stop_loss_qty)?;
        Self::validate_cycle_qty(
            cycle_opening_qty - group.opening_qty + opening_qty,
            self.opening_qty_limit,
        )?;

        group.orders.extend(orders);

        group.opening_qty = opening_qty;
        group.take_profit_qty = take_profit_qty;
        group.stop_loss_qty = stop_loss_qty;

        let now = Utc::now();
        self.is_persistence_needed = true;
        self.next_persistence_timestamp =
            now + Duration::milliseconds(PERSISTENCE_INTERVAL_IN_MILLIS);
        self.is_event_needed = true;
        self.next_event_timestamp = now + Duration::milliseconds(EVENT_INTERVAL_IN_MILLIS);

        Ok(())
    }

    pub fn delete_order(&mut self, group_id: Uuid, order_id: Uuid) -> Result<(), CycleError> {
        if self.status != CycleStatus::Active {
            return Err(CycleError::InvalidCycleStatus {
                status: self.status,
            });
        }

        let group = self
            .groups
            .get_mut(&group_id)
            .ok_or(CycleError::GroupNotFound { group_id })?;

        let order = group
            .orders
            .get_mut(&order_id)
            .ok_or(CycleError::OrderNotFound { order_id })?;

        if order.status != SyntheticOrderStatus::Waiting {
            return Err(CycleError::InvalidOrderStatus {
                order_id,
                status: order.status,
            });
        };

        match order.order_kind {
            OrderKind::Open => {
                let opening_qty = group.opening_qty - (order.qty - order.filled_qty);

                Self::validate_group_qty(opening_qty, group.take_profit_qty, group.stop_loss_qty)?;

                group.opening_qty = opening_qty;
            }
            OrderKind::TakeProfit => {
                let take_profit_qty = group.take_profit_qty - (order.qty - order.filled_qty);

                Self::validate_group_qty(group.opening_qty, take_profit_qty, group.stop_loss_qty)?;

                group.take_profit_qty = take_profit_qty;
            }
            OrderKind::StopLoss => {
                let stop_loss_qty = group.stop_loss_qty - (order.qty - order.filled_qty);

                Self::validate_group_qty(group.opening_qty, group.take_profit_qty, stop_loss_qty)?;

                group.stop_loss_qty = stop_loss_qty;
            }
        };

        order.status = SyntheticOrderStatus::Deleted;
        self.finish_if_completed();

        let now = Utc::now();
        self.is_persistence_needed = true;
        self.next_persistence_timestamp =
            now + Duration::milliseconds(PERSISTENCE_INTERVAL_IN_MILLIS);
        self.is_event_needed = true;
        self.next_event_timestamp = now + Duration::milliseconds(EVENT_INTERVAL_IN_MILLIS);

        Ok(())
    }

    pub fn update_order(
        &mut self,
        group_id: Uuid,
        order_id: Uuid,
        order_description: OrderDescription,
    ) -> Result<(), CycleError> {
        if self.status != CycleStatus::Active {
            return Err(CycleError::InvalidCycleStatus {
                status: self.status,
            });
        }

        let cycle_opening_qty = self
            .groups
            .values()
            .map(|group| group.opening_qty)
            .sum::<Decimal>();
        let group = self
            .groups
            .get_mut(&group_id)
            .ok_or(CycleError::GroupNotFound { group_id })?;

        let order = group
            .orders
            .get_mut(&order_id)
            .ok_or(CycleError::OrderNotFound { order_id })?;

        if order.status != SyntheticOrderStatus::Waiting {
            return Err(CycleError::InvalidOrderStatus {
                order_id,
                status: order.status,
            });
        }

        if order.order_kind != order_description.order_kind {
            return Err(CycleError::OrderKindMismatch {
                order_id,
                expected: order.order_kind,
                actual: order_description.order_kind,
            });
        };

        Self::validate_order_qty(order_description.qty, order.filled_qty)?;

        let mut opening_qty = group.opening_qty;
        let mut take_profit_qty = group.take_profit_qty;
        let mut stop_loss_qty = group.stop_loss_qty;
        match order_description.order_kind {
            OrderKind::Open => {
                opening_qty = opening_qty - order.qty + order_description.qty;
            }
            OrderKind::TakeProfit => {
                take_profit_qty = take_profit_qty - order.qty + order_description.qty;
            }
            OrderKind::StopLoss => {
                stop_loss_qty = stop_loss_qty - order.qty + order_description.qty;
            }
        }
        Self::validate_group_qty(opening_qty, take_profit_qty, stop_loss_qty)?;
        Self::validate_cycle_qty(
            cycle_opening_qty - group.opening_qty + opening_qty,
            self.opening_qty_limit,
        )?;

        group.opening_qty = opening_qty;
        group.take_profit_qty = take_profit_qty;
        group.stop_loss_qty = stop_loss_qty;
        order.qty = order_description.qty;
        order.price = order_description.price;

        let now = Utc::now();
        self.is_persistence_needed = true;
        self.next_persistence_timestamp =
            now + Duration::milliseconds(PERSISTENCE_INTERVAL_IN_MILLIS);
        self.is_event_needed = true;
        self.next_event_timestamp = now + Duration::milliseconds(EVENT_INTERVAL_IN_MILLIS);

        Ok(())
    }

    pub fn update_on_order_book(
        &mut self,
        trade_ticker: &str,
        asks: &[(Decimal, Decimal)],
        bids: &[(Decimal, Decimal)],
        is_snapshot: bool,
        timestamp: DateTime<Utc>,
    ) -> Result<(), CycleError> {
        if self.status != CycleStatus::Active {
            return Err(CycleError::InvalidCycleStatus {
                status: self.status,
            });
        }

        let asset = self
            .assets
            .get_mut(trade_ticker)
            .ok_or_else(|| CycleError::AssetNotFound {
                trade_ticker: trade_ticker.to_owned(),
            })?;
        asset.apply_order_book(asks, bids, is_snapshot, timestamp);

        let now = Utc::now();
        self.is_persistence_needed = now >= self.next_persistence_timestamp;
        self.is_event_needed = now >= self.next_event_timestamp;

        update_open_pnl(self, now);

        self.is_ready = self.assets.values().all(|asset| {
            asset.is_active
                && asset
                    .schedule_intervals
                    .iter()
                    .any(|interval| interval.start_time <= now && now < interval.end_time)
                && asset.order_book.as_ref().is_some_and(|book| {
                    book.asks.first_key_value().is_some()
                        && book.bids.last_key_value().is_some()
                        && book.timestamp + Duration::milliseconds(MAX_TIME_GAP_IN_MILLIS) >= now
                })
        });

        if self.is_ready {
            let mut buy_prices = HashMap::with_capacity(self.assets.len());
            let mut sell_prices = HashMap::with_capacity(self.assets.len());
            let mut price_error = None;
            for asset in self.assets.values() {
                let book = asset.order_book.as_ref().unwrap();
                let (best_ask, _) = book.asks.first_key_value().unwrap();
                let (best_bid, _) = book.bids.last_key_value().unwrap();
                let (buy_price, sell_price) = match &asset.synthetic_lot {
                    Some(lot) if lot.is_direct => (*best_ask, *best_bid),
                    Some(_) => (*best_bid, *best_ask),
                    None => {
                        let Some(mid) = best_ask
                            .checked_add(*best_bid)
                            .and_then(|sum| sum.checked_div(Decimal::TWO))
                        else {
                            price_error =
                                Some(anyhow::anyhow!("mid price overflow for {}", asset.ticker));
                            break;
                        };
                        (mid, mid)
                    }
                };
                buy_prices.insert(asset.ticker.clone(), buy_price);
                sell_prices.insert(asset.ticker.clone(), sell_price);
            }

            let spread_prices = match price_error {
                Some(error) => Err(error),
                None => self
                    .ast
                    .eval(&buy_prices)
                    .and_then(|buy| self.ast.eval(&sell_prices).map(|sell| (buy, sell))),
            };
            match spread_prices {
                Ok((spread_buy, spread_sell)) if self.active_lot.is_none() => {
                    self.select_order_for_execution(spread_buy, spread_sell);
                    let executing = self.groups.iter().find_map(|(group_id, group)| {
                        group
                            .orders
                            .values()
                            .find(|order| order.status == SyntheticOrderStatus::Executing)
                            .map(|order| (*group_id, order.id, order.order_kind))
                    });
                    if let Some((group_id, synthetic_order_id, kind)) = executing {
                        let buying_spread = match kind {
                            OrderKind::Open => self.direction == TradeDirection::Buy,
                            OrderKind::TakeProfit | OrderKind::StopLoss => {
                                self.direction == TradeDirection::Sell
                            }
                        };
                        let legs = self
                            .assets
                            .iter()
                            .filter_map(|(trade_ticker, asset)| {
                                let lot = asset.synthetic_lot.as_ref()?;
                                Some((
                                    trade_ticker.clone(),
                                    ExecutingLeg {
                                        side: if buying_spread == lot.is_direct {
                                            Side::Buy
                                        } else {
                                            Side::Sell
                                        },
                                        client_order_id: String::new(),
                                        order_id: None,
                                        qty: lot.size,
                                        filled_qty: Decimal::ZERO,
                                        spread_weighted_price_sum: Some(Decimal::ZERO),
                                        filled_amount: Some(Decimal::ZERO),
                                        fill_fees: Some(Decimal::ZERO),
                                        order_qty: lot.size,
                                        order_filled_qty: Decimal::ZERO,
                                        accounted_trade_ids: HashSet::new(),
                                        status: ExecutingLegStatus::New,
                                    },
                                ))
                            })
                            .collect();
                        self.active_lot = Some(ExecutingLot {
                            group_id,
                            synthetic_order_id,
                            legs,
                        });
                        self.is_persistence_needed = true;
                        self.is_event_needed = true;
                    }
                }
                Ok(_) => {}
                Err(_) => {
                    self.status = CycleStatus::Failed;
                    self.is_ready = false;
                }
            }
        }

        if self.status == CycleStatus::Failed {
            self.is_persistence_needed = true;
            self.is_event_needed = true;
        }

        if self.is_persistence_needed {
            self.next_persistence_timestamp =
                now + Duration::milliseconds(PERSISTENCE_INTERVAL_IN_MILLIS);
        }

        if self.is_event_needed {
            self.next_event_timestamp = now + Duration::milliseconds(EVENT_INTERVAL_IN_MILLIS);
        }

        Ok(())
    }

    pub fn update_on_order_placed(
        &mut self,
        trade_ticker: &str,
        order_id: String,
    ) -> Result<(), CycleError> {
        if self.status != CycleStatus::Active {
            return Err(CycleError::InvalidCycleStatus {
                status: self.status,
            });
        }

        let lot = self.active_lot.as_mut().ok_or(CycleError::NoExecutingLot)?;
        let leg = lot
            .legs
            .get_mut(trade_ticker)
            .ok_or_else(|| CycleError::LegNotFound {
                trade_ticker: trade_ticker.to_owned(),
            })?;
        if leg.status != ExecutingLegStatus::New {
            return Err(CycleError::InvalidLegStatus {
                trade_ticker: trade_ticker.to_owned(),
                status: leg.status,
            });
        }

        leg.order_id = Some(order_id);
        leg.status = ExecutingLegStatus::Placed;

        let now = Utc::now();
        self.is_persistence_needed = true;
        self.next_persistence_timestamp =
            now + Duration::milliseconds(PERSISTENCE_INTERVAL_IN_MILLIS);
        self.is_event_needed = true;
        self.next_event_timestamp = now + Duration::milliseconds(EVENT_INTERVAL_IN_MILLIS);

        Ok(())
    }

    pub fn update_on_order_placement_failed(
        &mut self,
        trade_ticker: &str,
    ) -> Result<(), CycleError> {
        if !matches!(self.status, CycleStatus::Active | CycleStatus::Failed) {
            return Err(CycleError::InvalidCycleStatus {
                status: self.status,
            });
        }

        let lot = self.active_lot.as_mut().ok_or(CycleError::NoExecutingLot)?;
        let leg = lot
            .legs
            .get_mut(trade_ticker)
            .ok_or_else(|| CycleError::LegNotFound {
                trade_ticker: trade_ticker.to_owned(),
            })?;
        if leg.status != ExecutingLegStatus::New {
            return Err(CycleError::InvalidLegStatus {
                trade_ticker: trade_ticker.to_owned(),
                status: leg.status,
            });
        }
        let group = self
            .groups
            .get_mut(&lot.group_id)
            .ok_or(CycleError::GroupNotFound {
                group_id: lot.group_id,
            })?;
        let order =
            group
                .orders
                .get_mut(&lot.synthetic_order_id)
                .ok_or(CycleError::OrderNotFound {
                    order_id: lot.synthetic_order_id,
                })?;

        leg.status = ExecutingLegStatus::Failed;
        order.status = SyntheticOrderStatus::Failed;
        self.status = CycleStatus::Failed;
        self.is_ready = false;

        let now = Utc::now();
        self.is_persistence_needed = true;
        self.next_persistence_timestamp =
            now + Duration::milliseconds(PERSISTENCE_INTERVAL_IN_MILLIS);
        self.is_event_needed = true;
        self.next_event_timestamp = now + Duration::milliseconds(EVENT_INTERVAL_IN_MILLIS);

        Ok(())
    }

    pub fn update_on_trade(
        &mut self,
        trade_id: String,
        trade_ticker: String,
        price: Decimal,
        size: Decimal,
        _timestamp: DateTime<Utc>,
        order_id: String,
    ) -> Result<(), CycleError> {
        if self.status != CycleStatus::Active {
            return Err(CycleError::InvalidCycleStatus {
                status: self.status,
            });
        }

        let lot = self.active_lot.as_mut().ok_or(CycleError::NoExecutingLot)?;

        let leg = lot
            .legs
            .get_mut(&trade_ticker)
            .ok_or_else(|| CycleError::LegNotFound {
                trade_ticker: trade_ticker.to_owned(),
            })?;

        if leg.order_id.as_deref() != Some(order_id.as_str()) {
            return Err(CycleError::OrderIdMismatch {
                trade_ticker: trade_ticker.to_owned(),
                expected: leg.order_id.clone(),
                actual: order_id,
            });
        }

        if leg.accounted_trade_ids.contains(&trade_id) {
            return Err(CycleError::TradeAlreadyAccounted { trade_id });
        }

        let group = self
            .groups
            .get_mut(&lot.group_id)
            .ok_or(CycleError::GroupNotFound {
                group_id: lot.group_id,
            })?;

        let order =
            group
                .orders
                .get_mut(&lot.synthetic_order_id)
                .ok_or(CycleError::OrderNotFound {
                    order_id: lot.synthetic_order_id,
                })?;

        let trade_price_amount = price.checked_mul(size);
        leg.spread_weighted_price_sum = leg
            .spread_weighted_price_sum
            .zip(trade_price_amount)
            .and_then(|(total, trade)| total.checked_add(trade));
        let trade_money = (|| {
            let asset = self.assets.get(&trade_ticker)?;
            let synthetic_lot = asset.synthetic_lot.as_ref()?;
            let money = trade_price_amount?.checked_mul(price_to_money(asset)?)?;
            Some((money, synthetic_lot))
        })();
        leg.filled_amount = leg
            .filled_amount
            .zip(trade_money)
            .and_then(|(total, (money, lot))| {
                if lot.is_direct {
                    total.checked_add(money)
                } else {
                    total.checked_sub(money)
                }
            });
        leg.fill_fees = leg
            .fill_fees
            .zip(trade_money)
            .and_then(|(total, (money, lot))| {
                total.checked_add(calculate_fee(&lot.taker_fee, money, size)?)
            });
        leg.filled_qty += size;
        leg.order_filled_qty += size;
        leg.accounted_trade_ids.insert(trade_id);

        let now = Utc::now();
        if lot.is_completed() {
            let lot_amount = lot.legs.values().try_fold(Decimal::ZERO, |total, leg| {
                total.checked_add(leg.filled_amount?)
            });
            let lot_fees = lot.legs.values().try_fold(Decimal::ZERO, |total, leg| {
                total.checked_add(leg.fill_fees?)
            });
            let lot_spread = (|| {
                let mut prices = HashMap::with_capacity(self.assets.len());
                for (ticker, asset) in &self.assets {
                    let price = if asset.synthetic_lot.is_some() {
                        let leg = lot.legs.get(ticker)?;
                        leg.spread_weighted_price_sum?.checked_div(leg.filled_qty)?
                    } else {
                        let book = asset.order_book.as_ref().filter(|book| {
                            book.timestamp + Duration::milliseconds(MAX_TIME_GAP_IN_MILLIS) >= now
                        })?;
                        let (ask, _) = book.asks.first_key_value()?;
                        let (bid, _) = book.bids.last_key_value()?;
                        ask.checked_add(*bid)?.checked_div(Decimal::TWO)?
                    };
                    prices.insert(asset.ticker.clone(), price);
                }
                self.ast.eval(&prices).ok()
            })();

            let previous_qty = order.filled_qty;
            order.filled_qty += Decimal::ONE;
            order.avg_fill_spread = if previous_qty.is_zero() {
                lot_spread
            } else {
                order
                    .avg_fill_spread
                    .zip(lot_spread)
                    .and_then(|(previous, spread)| {
                        previous
                            .checked_mul(previous_qty)?
                            .checked_add(spread)?
                            .checked_div(order.filled_qty)
                    })
            };
            order.filled_amount = order
                .filled_amount
                .zip(lot_amount)
                .and_then(|(total, amount)| total.checked_add(amount));
            order.fill_fees = order
                .fill_fees
                .zip(lot_fees)
                .and_then(|(total, fees)| total.checked_add(fees));
            match order.order_kind {
                OrderKind::Open => group.opening_filled_qty += Decimal::ONE,
                OrderKind::TakeProfit => group.take_profit_filled_qty += Decimal::ONE,
                OrderKind::StopLoss => group.stop_loss_filled_qty += Decimal::ONE,
            }
            if order.filled_qty == order.qty {
                order.status = SyntheticOrderStatus::Finished;
            }

            let closed_qty = group.take_profit_filled_qty + group.stop_loss_filled_qty;
            group.closed_pnl = if closed_qty.is_zero() {
                Some(Decimal::ZERO)
            } else {
                (|| {
                    let mut opening_totals = (Decimal::ZERO, Decimal::ZERO);
                    let mut closing_totals = (Decimal::ZERO, Decimal::ZERO);
                    for order in group.orders.values() {
                        let (amount, fees) = match order.order_kind {
                            OrderKind::Open => &mut opening_totals,
                            OrderKind::TakeProfit | OrderKind::StopLoss => &mut closing_totals,
                        };
                        *amount = amount.checked_add(order.filled_amount?)?;
                        *fees = fees.checked_add(order.fill_fees?)?;
                    }
                    let (opening_amount, opening_fees) = opening_totals;
                    let (closing_amount, closing_fees) = closing_totals;
                    let (matched_amount, matched_fees) = if closed_qty == group.opening_filled_qty {
                        opening_totals
                    } else {
                        (
                            opening_amount
                                .checked_div(group.opening_filled_qty)?
                                .checked_mul(closed_qty)?,
                            opening_fees
                                .checked_div(group.opening_filled_qty)?
                                .checked_mul(closed_qty)?,
                        )
                    };
                    let gross_pnl = match self.direction {
                        TradeDirection::Buy => closing_amount.checked_sub(matched_amount)?,
                        TradeDirection::Sell => matched_amount.checked_sub(closing_amount)?,
                    };
                    gross_pnl
                        .checked_sub(matched_fees)?
                        .checked_sub(closing_fees)
                })()
            };
            self.closed_pnl = self
                .groups
                .values()
                .try_fold(Decimal::ZERO, |total, group| {
                    total.checked_add(group.closed_pnl?)
                });

            self.active_lot = None;
            update_open_pnl(self, now);
            self.finish_if_completed();
        }

        self.is_persistence_needed = true;
        self.next_persistence_timestamp =
            now + Duration::milliseconds(PERSISTENCE_INTERVAL_IN_MILLIS);
        self.is_event_needed = true;
        self.next_event_timestamp = now + Duration::milliseconds(EVENT_INTERVAL_IN_MILLIS);

        Ok(())
    }

    pub fn update_on_order_state(
        &mut self,
        order_id: String,
        status: OrderStatus,
        order: AccountOrderDescription,
        _transact_at: DateTime<Utc>,
    ) -> Result<(), CycleError> {
        if self.status != CycleStatus::Active {
            return Err(CycleError::InvalidCycleStatus {
                status: self.status,
            });
        }

        let lot = self.active_lot.as_mut().ok_or(CycleError::NoExecutingLot)?;

        let leg = lot
            .legs
            .get_mut(&order.trade_ticker)
            .ok_or_else(|| CycleError::LegNotFound {
                trade_ticker: order.trade_ticker.to_owned(),
            })?;

        if leg.order_id.as_deref() != Some(order_id.as_str()) {
            return Err(CycleError::OrderIdMismatch {
                trade_ticker: order.trade_ticker.to_owned(),
                expected: leg.order_id.clone(),
                actual: order_id,
            });
        }

        if matches!(
            status,
            OrderStatus::Rejected
                | OrderStatus::Failed
                | OrderStatus::DeniedByBroker
                | OrderStatus::RejectedByExchange
        ) {
            let group = self
                .groups
                .get_mut(&lot.group_id)
                .ok_or(CycleError::GroupNotFound {
                    group_id: lot.group_id,
                })?;
            let order =
                group
                    .orders
                    .get_mut(&lot.synthetic_order_id)
                    .ok_or(CycleError::OrderNotFound {
                        order_id: lot.synthetic_order_id,
                    })?;

            leg.status = ExecutingLegStatus::Failed;
            order.status = SyntheticOrderStatus::Failed;
            self.status = CycleStatus::Failed;
            self.is_ready = false;
        } else if leg.status == ExecutingLegStatus::Placed
            && matches!(status, OrderStatus::Canceled | OrderStatus::Expired)
        {
            leg.order_qty = leg.qty - leg.filled_qty;
            leg.order_filled_qty = Decimal::ZERO;
            leg.client_order_id = String::new();
            leg.order_id = None;
            leg.status = ExecutingLegStatus::New;
        } else {
            return Ok(());
        }

        let now = Utc::now();
        self.is_persistence_needed = true;
        self.next_persistence_timestamp =
            now + Duration::milliseconds(PERSISTENCE_INTERVAL_IN_MILLIS);
        self.is_event_needed = true;
        self.next_event_timestamp = now + Duration::milliseconds(EVENT_INTERVAL_IN_MILLIS);

        Ok(())
    }

    pub fn update_asset_active_status(
        &mut self,
        trade_ticker: &str,
        is_active: bool,
    ) -> Result<(), CycleError> {
        if self.status == CycleStatus::Finished {
            return Err(CycleError::InvalidCycleStatus {
                status: self.status,
            });
        }

        let asset = self
            .assets
            .get_mut(trade_ticker)
            .ok_or_else(|| CycleError::AssetNotFound {
                trade_ticker: trade_ticker.to_owned(),
            })?;
        asset.is_active = is_active;

        let now = Utc::now();
        if !is_active {
            self.is_ready = false;
        }
        self.is_persistence_needed = true;
        self.next_persistence_timestamp =
            now + Duration::milliseconds(PERSISTENCE_INTERVAL_IN_MILLIS);
        self.is_event_needed = true;
        self.next_event_timestamp = now + Duration::milliseconds(EVENT_INTERVAL_IN_MILLIS);
        Ok(())
    }

    pub fn update_asset_schedule(
        &mut self,
        trade_ticker: &str,
        schedule_intervals: Vec<ScheduleInterval>,
    ) -> Result<(), CycleError> {
        if self.status == CycleStatus::Finished {
            return Err(CycleError::InvalidCycleStatus {
                status: self.status,
            });
        }

        let asset = self
            .assets
            .get_mut(trade_ticker)
            .ok_or_else(|| CycleError::AssetNotFound {
                trade_ticker: trade_ticker.to_owned(),
            })?;
        asset.schedule_intervals = schedule_intervals;

        let now = Utc::now();
        if !asset
            .schedule_intervals
            .iter()
            .any(|interval| interval.start_time <= now && now < interval.end_time)
        {
            self.is_ready = false;
        }
        self.is_persistence_needed = true;
        self.next_persistence_timestamp =
            now + Duration::milliseconds(PERSISTENCE_INTERVAL_IN_MILLIS);
        self.is_event_needed = true;
        self.next_event_timestamp = now + Duration::milliseconds(EVENT_INTERVAL_IN_MILLIS);
        Ok(())
    }

    fn finish_if_completed(&mut self) {
        let can_finish = self.active_lot.is_none()
            && self.groups.values().all(|group| {
                group.opening_filled_qty
                    == group.take_profit_filled_qty + group.stop_loss_filled_qty
                    && group.orders.values().all(|order| {
                        if order.order_kind == OrderKind::Open {
                            matches!(
                                order.status,
                                SyntheticOrderStatus::Finished | SyntheticOrderStatus::Deleted
                            )
                        } else {
                            matches!(
                                order.status,
                                SyntheticOrderStatus::Finished
                                    | SyntheticOrderStatus::Deleted
                                    | SyntheticOrderStatus::Waiting
                                    | SyntheticOrderStatus::Executing
                            )
                        }
                    })
            });

        if can_finish {
            self.groups.values_mut().for_each(|group| {
                group
                    .orders
                    .values_mut()
                    .filter(|order| {
                        matches!(
                            order.status,
                            SyntheticOrderStatus::Waiting | SyntheticOrderStatus::Executing
                        )
                    })
                    .for_each(|order| order.status = SyntheticOrderStatus::Deleted);

                group.take_profit_qty = group.take_profit_filled_qty;
                group.stop_loss_qty = group.stop_loss_filled_qty;
            });

            self.status = CycleStatus::Finished;
            self.is_ready = false;
        }
    }

    fn select_order_for_execution(&mut self, spread_buy: Decimal, spread_sell: Decimal) {
        let matches_conditions = |group: &Group, order: &Order| {
            let price_matches = match (self.direction, order.order_kind) {
                (TradeDirection::Sell, OrderKind::Open) => spread_sell >= order.price,
                (TradeDirection::Sell, OrderKind::TakeProfit) => spread_buy <= order.price,
                (TradeDirection::Sell, OrderKind::StopLoss) => spread_buy >= order.price,
                (TradeDirection::Buy, OrderKind::Open) => spread_buy <= order.price,
                (TradeDirection::Buy, OrderKind::TakeProfit) => spread_sell >= order.price,
                (TradeDirection::Buy, OrderKind::StopLoss) => spread_sell <= order.price,
            };
            let has_close_qty = match order.order_kind {
                OrderKind::Open => false,
                OrderKind::TakeProfit | OrderKind::StopLoss => {
                    group.opening_filled_qty
                        - group.take_profit_filled_qty
                        - group.stop_loss_filled_qty
                        >= Decimal::ONE
                }
            };
            price_matches && (order.order_kind == OrderKind::Open || has_close_qty)
        };

        let executing = self.groups.iter().find_map(|(group_id, group)| {
            group
                .orders
                .values()
                .find(|order| order.status == SyntheticOrderStatus::Executing)
                .map(|order| (*group_id, order.id, matches_conditions(group, order)))
        });
        let mut changed = false;
        if let Some((group_id, order_id, matches)) = executing {
            if matches {
                return;
            }
            self.groups
                .get_mut(&group_id)
                .unwrap()
                .orders
                .get_mut(&order_id)
                .unwrap()
                .status = SyntheticOrderStatus::Waiting;
            changed = true;
        }

        let mut candidates = Vec::new();
        for (group_id, group) in &self.groups {
            for order in group.orders.values() {
                if order.status == SyntheticOrderStatus::Waiting && matches_conditions(group, order)
                {
                    candidates.push((*group_id, order));
                }
            }
        }

        let priority = |kind| match kind {
            OrderKind::StopLoss => 0,
            OrderKind::TakeProfit => 1,
            OrderKind::Open => 2,
        };
        candidates.sort_by(|(left_group, left), (right_group, right)| {
            priority(left.order_kind)
                .cmp(&priority(right.order_kind))
                .then_with(|| match (self.direction, left.order_kind) {
                    (TradeDirection::Sell, OrderKind::Open | OrderKind::StopLoss)
                    | (TradeDirection::Buy, OrderKind::TakeProfit) => left.price.cmp(&right.price),
                    _ => right.price.cmp(&left.price),
                })
                .then_with(|| left.id.cmp(&right.id))
                .then_with(|| left_group.cmp(right_group))
        });
        let selected = candidates
            .first()
            .map(|(group_id, order)| (*group_id, order.id));
        if let Some((group_id, order_id)) = selected {
            self.groups
                .get_mut(&group_id)
                .unwrap()
                .orders
                .get_mut(&order_id)
                .unwrap()
                .status = SyntheticOrderStatus::Executing;
            changed = true;
        }
        if changed {
            self.is_persistence_needed = true;
            self.is_event_needed = true;
        }
    }
}

fn price_to_money(asset: &Asset) -> Option<Decimal> {
    match asset.tick_step_price_in_variation_margin_currency {
        Some(value) => value.checked_div(asset.tick_size),
        None => Some(Decimal::ONE),
    }
}

fn calculate_fee(fee: &Fee, amount: Decimal, size: Decimal) -> Option<Decimal> {
    let fixed = fee.fix_per_unit.checked_mul(size)?;
    let variable = fee.rate_per_unit.checked_mul(amount.abs())?;
    fixed.checked_add(variable)
}

fn update_open_pnl(cycle: &mut Cycle, now: DateTime<Utc>) {
    let buying_spread = cycle.direction == TradeDirection::Sell;
    let closing_totals = cycle
        .assets
        .values()
        .filter_map(|asset| asset.synthetic_lot.as_ref().map(|lot| (asset, lot)))
        .try_fold(
            (Decimal::ZERO, Decimal::ZERO),
            |(price, fees), (asset, lot)| {
                let book = asset.order_book.as_ref().filter(|book| {
                    book.timestamp + Duration::milliseconds(MAX_TIME_GAP_IN_MILLIS) >= now
                })?;
                let (quote, _) = if buying_spread == lot.is_direct {
                    book.asks.first_key_value()?
                } else {
                    book.bids.last_key_value()?
                };
                let leg_price = quote
                    .checked_mul(lot.size)?
                    .checked_mul(price_to_money(asset)?)?;
                let price = if lot.is_direct {
                    price.checked_add(leg_price)?
                } else {
                    price.checked_sub(leg_price)?
                };
                let fee = calculate_fee(&lot.taker_fee, leg_price, lot.size)?;
                Some((price, fees.checked_add(fee)?))
            },
        );

    for group in cycle.groups.values_mut() {
        let closed_qty = group.take_profit_filled_qty + group.stop_loss_filled_qty;
        let remaining_qty = group.opening_filled_qty - closed_qty;
        group.open_pnl = if remaining_qty.is_zero() {
            Some(Decimal::ZERO)
        } else {
            (|| {
                let (closing_price, estimated_closing_fee) = closing_totals?;
                let (opening_amount, opening_fees) = group
                    .orders
                    .values()
                    .filter(|order| order.order_kind == OrderKind::Open)
                    .try_fold((Decimal::ZERO, Decimal::ZERO), |(amount, fees), order| {
                        Some((
                            amount.checked_add(order.filled_amount?)?,
                            fees.checked_add(order.fill_fees?)?,
                        ))
                    })?;
                let opening = opening_amount.checked_div(group.opening_filled_qty)?;
                let opening_fee = opening_fees.checked_div(group.opening_filled_qty)?;
                let difference = match cycle.direction {
                    TradeDirection::Buy => closing_price.checked_sub(opening)?,
                    TradeDirection::Sell => opening.checked_sub(closing_price)?,
                };
                difference
                    .checked_sub(opening_fee)?
                    .checked_sub(estimated_closing_fee)?
                    .checked_mul(remaining_qty)
            })()
        };
    }

    cycle.open_pnl = cycle
        .groups
        .values()
        .try_fold(Decimal::ZERO, |total, group| {
            total.checked_add(group.open_pnl?)
        });
}

#[derive(Debug, Default, Deserialize, Serialize, Clone)]
pub struct Fee {
    pub fix_per_unit: Decimal,
    pub rate_per_unit: Decimal,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct SyntheticLot {
    pub size: Decimal,
    pub is_direct: bool,
    #[serde(default)]
    pub maker_fee: Fee,
    #[serde(default)]
    pub taker_fee: Fee,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ScheduleInterval {
    pub r#type: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Asset {
    pub account_id: String,
    pub ticker: String,
    pub trade_ticker: String,
    pub step_size: Decimal,
    pub tick_size: Decimal,
    pub tick_step_price_in_variation_margin_currency: Option<Decimal>,
    pub synthetic_lot: Option<SyntheticLot>,
    pub is_active: bool,
    pub schedule_intervals: Vec<ScheduleInterval>,
    #[serde(skip)]
    pub order_book: Option<OrderBook>,
}

impl Asset {
    fn apply_order_book(
        &mut self,
        asks: &[(Decimal, Decimal)],
        bids: &[(Decimal, Decimal)],
        is_snapshot: bool,
        timestamp: DateTime<Utc>,
    ) {
        if self.order_book.is_none() && is_snapshot {
            self.order_book = Some(OrderBook {
                asks: BTreeMap::new(),
                bids: BTreeMap::new(),
                timestamp,
            });
        }

        if let Some(book) = self.order_book.as_mut() {
            book.apply(asks, bids, is_snapshot, timestamp);
        }
    }
}

#[derive(Debug, Clone)]
pub struct OrderBook {
    pub asks: BTreeMap<Decimal, Decimal>,
    pub bids: BTreeMap<Decimal, Decimal>,
    pub timestamp: DateTime<Utc>,
}

impl OrderBook {
    fn apply(
        &mut self,
        asks: &[(Decimal, Decimal)],
        bids: &[(Decimal, Decimal)],
        is_snapshot: bool,
        timestamp: DateTime<Utc>,
    ) {
        if is_snapshot {
            self.asks.clear();
            self.bids.clear();
        };

        Self::apply_levels(&mut self.asks, asks);
        Self::apply_levels(&mut self.bids, bids);

        self.timestamp = timestamp;
    }

    fn apply_levels(levels: &mut BTreeMap<Decimal, Decimal>, update: &[(Decimal, Decimal)]) {
        for (price, quantity) in update {
            if *quantity == Decimal::ZERO {
                levels.remove(price);
            } else {
                levels.insert(*price, *quantity);
            }
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ExecutingLot {
    pub group_id: Uuid,
    pub synthetic_order_id: Uuid,
    pub legs: HashMap<String, ExecutingLeg>,
}

impl ExecutingLot {
    pub fn is_completed(&self) -> bool {
        !self.legs.is_empty() && self.legs.values().all(|leg| leg.filled_qty == leg.qty)
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ExecutingLeg {
    pub side: Side,
    pub qty: Decimal,
    pub filled_qty: Decimal,
    spread_weighted_price_sum: Option<Decimal>,
    filled_amount: Option<Decimal>,
    fill_fees: Option<Decimal>,
    pub client_order_id: String,
    pub order_id: Option<String>,
    pub order_qty: Decimal,
    pub order_filled_qty: Decimal,
    pub accounted_trade_ids: HashSet<String>,
    pub status: ExecutingLegStatus,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Group {
    pub id: Uuid,
    pub number: Option<u64>,
    pub orders: HashMap<Uuid, Order>,
    pub opening_qty: Decimal,
    pub opening_filled_qty: Decimal,
    pub take_profit_qty: Decimal,
    pub take_profit_filled_qty: Decimal,
    pub stop_loss_qty: Decimal,
    pub stop_loss_filled_qty: Decimal,
    pub open_pnl: Option<Decimal>,
    pub closed_pnl: Option<Decimal>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Order {
    pub id: Uuid,
    pub number: Option<u64>,
    pub order_kind: OrderKind,
    pub qty: Decimal,
    pub price: Decimal,
    pub status: SyntheticOrderStatus,
    pub filled_qty: Decimal,
    pub avg_fill_spread: Option<Decimal>,
    pub filled_amount: Option<Decimal>,
    pub fill_fees: Option<Decimal>,
}

#[derive(Debug)]
pub struct AssetDescription {
    pub account_id: String,
    pub ticker: String,
    pub trade_ticker: String,
    pub step_size: Decimal,
    pub tick_size: Decimal,
    pub tick_step_price_in_variation_margin_currency: Option<Decimal>,
    pub synthetic_lot: Option<SyntheticLot>,
    pub is_active: bool,
    pub schedule_intervals: Vec<ScheduleInterval>,
}

#[derive(Debug)]
pub struct OrderDescription {
    pub order_kind: OrderKind,
    pub price: Decimal,
    pub qty: Decimal,
}

#[derive(Debug)]
pub struct AccountOrderDescription {
    pub account_id: String,
    pub trade_ticker: String,
}

#[cfg(test)]
#[path = "cycle_tests.rs"]
mod tests;

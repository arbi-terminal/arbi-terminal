use backend::api::{
    OrderKind,
    service::results::{Group, Order},
};
use rust_decimal::Decimal;

/// A cycle's or group's volumes, in spread lots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Volumes {
    /// All entries' quantity.
    pub(super) entry: Decimal,
    /// Entries filled.
    pub(super) filled: Decimal,
    /// Entries filled less exits filled.
    pub(super) open: Decimal,
}

impl Volumes {
    const ZERO: Self = Self {
        entry: Decimal::ZERO,
        filled: Decimal::ZERO,
        open: Decimal::ZERO,
    };

    /// `None` if a sum overflows.
    pub(super) fn of_group(group: &Group) -> Option<Self> {
        let open = group
            .opening_filled_qty
            .checked_sub(group.take_profit_filled_qty)?
            .checked_sub(group.stop_loss_filled_qty)?;
        Some(Self {
            entry: group.opening_qty,
            filled: group.opening_filled_qty,
            open,
        })
    }

    /// The sum over the groups; `None` if a sum overflows.
    pub(super) fn of_groups<'a>(groups: impl IntoIterator<Item = &'a Group>) -> Option<Self> {
        groups.into_iter().try_fold(Self::ZERO, |sum, group| {
            let group = Self::of_group(group)?;
            Some(Self {
                entry: sum.entry.checked_add(group.entry)?,
                filled: sum.filled.checked_add(group.filled)?,
                open: sum.open.checked_add(group.open)?,
            })
        })
    }
}

/// By number, then entry, take profit, stop loss; orders without a number
/// last.
pub(super) fn sorted_orders<'a>(orders: impl IntoIterator<Item = &'a Order>) -> Vec<&'a Order> {
    let mut orders: Vec<&Order> = orders.into_iter().collect();
    orders.sort_by_key(|order| {
        (
            order.number.is_none(),
            order.number,
            kind_rank(order.opder_kind),
            order.id,
        )
    });
    orders
}

/// By number; groups without a number last.
pub(super) fn sorted_groups<'a>(groups: impl IntoIterator<Item = &'a Group>) -> Vec<&'a Group> {
    let mut groups: Vec<&Group> = groups.into_iter().collect();
    groups.sort_by_key(|group| (group.number.is_none(), group.number, group.id));
    groups
}

fn kind_rank(kind: OrderKind) -> u8 {
    match kind {
        OrderKind::Open => 0,
        OrderKind::TakeProfit => 1,
        OrderKind::StopLoss => 2,
    }
}

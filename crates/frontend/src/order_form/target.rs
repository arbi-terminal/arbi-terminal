use backend::api::{
    CycleStatus, OrderKind, SyntheticOrderStatus, TradeDirection,
    service::{
        commands::DeleteOrder,
        results::{Cycle, Group, Order},
    },
};
use rust_decimal::Decimal;
use uuid::Uuid;

use super::draft::Totals;
use crate::models::CycleList;

/// Where the form's orders go for a spread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// No unfinished cycle: the orders start one.
    New,
    /// The spread's running cycle: the orders join its group.
    Existing(ExistingCycle),
    Unavailable(Unavailable),
}

/// The running cycle and the group new orders join.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExistingCycle {
    pub(super) cycle_id: Uuid,
    pub(super) group_id: Uuid,
    pub(super) direction: TradeDirection,
    /// The group's volumes before the new orders.
    pub(super) totals: Totals,
    /// `None` when the sum is beyond `Decimal`.
    pub(super) limit_left: Option<Decimal>,
}

/// What the entries leave of the cycle's own limit, set when it was created.
/// Filled entries count too: closing frees nothing.
fn limit_left(cycle: &Cycle) -> Option<Decimal> {
    cycle
        .groups
        .values()
        .try_fold(cycle.opening_qty_limit, |left, group| {
            left.checked_sub(group.opening_qty)
        })
}

/// Why no orders can be placed now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unavailable {
    /// A cycle for the spread is on its way: another would make two.
    Creating,
    CyclesLoading,
    CyclesFailed,
    /// Its cycle stopped on an error; the backend takes no orders into it.
    Stopped,
    /// More than one unfinished cycle; a spread should have one.
    SeveralCycles,
    /// The cycle has no group to add to.
    NoGroup,
}

/// Where new orders for the spread go: they start a cycle or join the
/// unfinished one. A stopped cycle is unfinished too, so it blocks a new one.
/// While the cycle list is not loaded, that is the reason given, even if a
/// cycle is being created.
pub(crate) fn target(list: &CycleList, creating: bool, spread_id: Uuid) -> Target {
    let cycles = match list {
        CycleList::Loading => return Target::Unavailable(Unavailable::CyclesLoading),
        CycleList::Failed => return Target::Unavailable(Unavailable::CyclesFailed),
        CycleList::Loaded(cycles) => cycles,
    };
    if creating {
        return Target::Unavailable(Unavailable::Creating);
    }
    let mut unfinished = cycles
        .iter()
        .filter(|cycle| cycle.spread_id == spread_id && cycle.status != CycleStatus::Finished);
    let Some(cycle) = unfinished.next() else {
        return Target::New;
    };
    if unfinished.next().is_some() {
        return Target::Unavailable(Unavailable::SeveralCycles);
    }
    if cycle.status == CycleStatus::Failed {
        return Target::Unavailable(Unavailable::Stopped);
    }
    existing(cycle)
}

/// The cycle's first group by number; it has only one for now, «G1».
fn existing(cycle: &Cycle) -> Target {
    let Some(group) = cycle
        .groups
        .values()
        .min_by_key(|group| (group.number.is_none(), group.number, group.id))
    else {
        return Target::Unavailable(Unavailable::NoGroup);
    };
    Target::Existing(ExistingCycle {
        cycle_id: cycle.id,
        group_id: group.id,
        direction: cycle.direction,
        totals: totals(group),
        limit_left: limit_left(cycle),
    })
}

/// The group, as a place for new orders: the backend adds orders to a
/// running cycle only.
pub(crate) fn group_target(cycle: &Cycle, group: &Group) -> Option<ExistingCycle> {
    (cycle.status == CycleStatus::Active).then(|| ExistingCycle {
        cycle_id: cycle.id,
        group_id: group.id,
        direction: cycle.direction,
        totals: totals(group),
        limit_left: limit_left(cycle),
    })
}

fn totals(group: &Group) -> Totals {
    Totals {
        entry: group.opening_qty,
        take_profit: group.take_profit_qty,
        stop_loss: group.stop_loss_qty,
    }
}

/// An order the user may change or delete, with what its group holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EditableOrder {
    pub(super) cycle_id: Uuid,
    pub(super) group_id: Uuid,
    pub(super) order_id: Uuid,
    pub(super) kind: OrderKind,
    pub(super) price: Decimal,
    pub(super) qty: Decimal,
    pub(super) filled: Decimal,
    /// The group's volumes, this order's included.
    pub(super) totals: Totals,
    /// The group is its cycle's only one: deleting the cycle takes no
    /// other group along.
    pub(super) only_group: bool,
    /// This order not counted, so it is the most the order may become. `None`
    /// for an exit, or when the sum is beyond `Decimal`.
    pub(super) limit_left: Option<Decimal>,
}

impl EditableOrder {
    pub(crate) fn cycle_id(&self) -> Uuid {
        self.cycle_id
    }

    pub(crate) fn delete_command(&self) -> DeleteOrder {
        DeleteOrder {
            id: self.cycle_id,
            group_id: self.group_id,
            order_id: self.order_id,
        }
    }
}

/// Why an order cannot be changed or deleted now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Locked {
    /// The backend changes orders of a running cycle only.
    CycleNotActive,
    Executing,
    Failed,
    Finished,
    Deleted,
}

/// The backend changes and deletes only an order that waits, in a running
/// cycle.
pub(crate) fn editable(
    cycle: &Cycle,
    group: &Group,
    order: &Order,
) -> Result<EditableOrder, Locked> {
    if cycle.status != CycleStatus::Active {
        return Err(Locked::CycleNotActive);
    }
    match order.status {
        SyntheticOrderStatus::Waiting => {}
        SyntheticOrderStatus::Executing => return Err(Locked::Executing),
        SyntheticOrderStatus::Failed => return Err(Locked::Failed),
        SyntheticOrderStatus::Finished => return Err(Locked::Finished),
        SyntheticOrderStatus::Deleted => return Err(Locked::Deleted),
    }
    Ok(EditableOrder {
        cycle_id: cycle.id,
        group_id: group.id,
        order_id: order.id,
        kind: order.opder_kind,
        price: order.price,
        qty: order.qty,
        filled: order.filled_qty,
        totals: totals(group),
        only_group: cycle.groups.len() == 1,
        limit_left: match order.opder_kind {
            OrderKind::Open => limit_left(cycle).and_then(|left| left.checked_add(order.qty)),
            OrderKind::TakeProfit | OrderKind::StopLoss => None,
        },
    })
}

/// What deleting an order comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Deletion {
    Order,
    /// Deletes the whole cycle. The order is the only entry left, nothing is
    /// filled, and the cycle has no other group. The backend refuses to leave
    /// a group without entries, so the order cannot be deleted alone.
    Cycle,
    /// Not possible. The order is the group's only entry left, nothing is
    /// filled, and the cycle has other groups. The order cannot be deleted
    /// alone, and deleting the cycle would take the other groups along.
    LastEntryOfGroup,
    /// Without this entry the exits would exceed the entries.
    OverBudget,
}

/// Only an entry's unfilled part leaves the entries; exits only shrink.
/// A sum beyond `Decimal` is left to the backend to judge.
pub(crate) fn deletion(order: &EditableOrder) -> Deletion {
    if order.kind != OrderKind::Open {
        return Deletion::Order;
    }
    let Some(entry) = order
        .qty
        .checked_sub(order.filled)
        .and_then(|unfilled| order.totals.entry.checked_sub(unfilled))
    else {
        return Deletion::Order;
    };
    if entry <= Decimal::ZERO {
        if order.only_group {
            Deletion::Cycle
        } else {
            Deletion::LastEntryOfGroup
        }
    } else if order.totals.take_profit > entry || order.totals.stop_loss > entry {
        Deletion::OverBudget
    } else {
        Deletion::Order
    }
}

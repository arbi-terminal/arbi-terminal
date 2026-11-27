use std::collections::{HashMap, HashSet};

use backend::api::{
    CycleStatus, OrderKind, SyntheticOrderStatus, TradeDirection,
    service::{
        commands::{Delete, DeleteOrder},
        errors::Error as ServiceError,
        events::{CycleUpdated, Event},
        queries::GetCycle,
        results::Cycle,
    },
};
use chrono::Local;
use gpui_kit::*;
use tracing::warn;
use uuid::Uuid;

use crate::BackendAPI;

/// What the model cannot show itself: it has no window.
pub(crate) enum CyclesEvent {
    DeleteFailed {
        name: String,
    },
    /// `order` as the cycles panel names it («TP 1»); `cycle` tells which.
    DeleteOrderFailed {
        order: String,
        cycle: String,
    },
}

/// The cycles from the last load, kept current by the service events.
pub(crate) enum CycleList {
    Loading,
    Failed,
    /// Newest first.
    Loaded(Vec<Cycle>),
}

/// A cycle asked for and not yet in the list.
struct NewCycle {
    spread_id: Uuid,
    /// The backend has made it; until then the request is on its way.
    confirmed: bool,
    /// The latest update that came before the cycle was in the list: put
    /// on it once it is, so a fast change (a stop) is not lost.
    last_update: Option<CycleUpdated>,
}

/// All the user's cycles: the only reader of the service event stream.
pub(crate) struct Cycles {
    backend_api: BackendAPI,
    list: CycleList,
    /// Asked to be deleted, no answer yet.
    deleting: HashSet<Uuid>,
    /// Orders asked to be deleted, no answer yet.
    deleting_orders: HashSet<Uuid>,
    /// Asked to be created, by cycle id; the id is the frontend's.
    creating: HashMap<Uuid, NewCycle>,
    _load_task: Task<()>,
    _events_task: Task<()>,
}

impl EventEmitter<CyclesEvent> for Cycles {}

impl Cycles {
    pub(crate) fn new(backend_api: BackendAPI, cx: &mut Context<Self>) -> Self {
        let events_api = backend_api.clone();
        let events_task = cx.spawn(async move |cycles, cx| {
            while let Some(event) = events_api.next_service_event().await {
                if cycles
                    .update(cx, |cycles, cx| cycles.service_event(event, cx))
                    .is_err()
                {
                    return;
                }
            }
            warn!("service event stream closed");
        });
        let load_task = load(&backend_api, cx);
        Self {
            backend_api,
            list: CycleList::Loading,
            deleting: HashSet::new(),
            deleting_orders: HashSet::new(),
            creating: HashMap::new(),
            _load_task: load_task,
            _events_task: events_task,
        }
    }

    pub(crate) fn list(&self) -> &CycleList {
        &self.list
    }

    /// `None` too while the list is not loaded.
    pub(crate) fn cycle(&self, id: Uuid) -> Option<&Cycle> {
        match &self.list {
            CycleList::Loaded(list) => list.iter().find(|cycle| cycle.id == id),
            CycleList::Loading | CycleList::Failed => None,
        }
    }

    /// Replacing the task drops a load still under way: its answer cannot land.
    pub(crate) fn reload(&mut self, cx: &mut Context<Self>) {
        self.list = CycleList::Loading;
        self._load_task = load(&self.backend_api, cx);
        cx.notify();
    }

    pub(crate) fn is_deleting(&self, id: Uuid) -> bool {
        self.deleting.contains(&id)
    }

    pub(crate) fn is_deleting_order(&self, order_id: Uuid) -> bool {
        self.deleting_orders.contains(&order_id)
    }

    /// Once at a time per order; detached, as `delete`. The backend checks
    /// the order itself.
    pub(crate) fn delete_order(
        &mut self,
        command: DeleteOrder,
        order_name: String,
        cycle_name: String,
        cx: &mut Context<Self>,
    ) {
        if !self.deleting_orders.insert(command.order_id) {
            return;
        }
        let backend_api = self.backend_api.clone();
        cx.spawn(async move |cycles, cx| {
            let result = backend_api.delete_order(&command).await;
            // Fails only when the model is gone: nobody is left to show it to.
            let _ = cycles.update(cx, |cycles, cx| {
                cycles.order_deleted(command, order_name, cycle_name, result, cx)
            });
        })
        .detach();
        cx.notify();
    }

    /// The backend keeps a deleted order, marked; the cycle's next update
    /// brings the group's new volumes. Marked here at once, so the order
    /// does not look alive until then.
    fn order_deleted(
        &mut self,
        command: DeleteOrder,
        order_name: String,
        cycle_name: String,
        result: Result<(), ServiceError>,
        cx: &mut Context<Self>,
    ) {
        self.deleting_orders.remove(&command.order_id);
        match result {
            Ok(()) => {
                if let CycleList::Loaded(list) = &mut self.list
                    && let Some(order) = list
                        .iter_mut()
                        .find(|cycle| cycle.id == command.id)
                        .and_then(|cycle| cycle.groups.get_mut(&command.group_id))
                        .and_then(|group| group.orders.get_mut(&command.order_id))
                {
                    order.status = SyntheticOrderStatus::Deleted;
                }
            }
            Err(error) => {
                warn!(order = %command.order_id, %error, "deleting order failed");
                cx.emit(CyclesEvent::DeleteOrderFailed {
                    order: order_name,
                    cycle: cycle_name,
                });
            }
        }
        cx.notify();
    }

    /// A cycle of the spread is on its way, from the request until it is in
    /// the list: a second one now would make two.
    pub(crate) fn is_creating(&self, spread_id: Uuid) -> bool {
        self.creating
            .values()
            .any(|cycle| cycle.spread_id == spread_id)
    }

    /// Only a listed cycle, once at a time. The task is detached: a request
    /// already sent cannot be taken back, so holding it would cancel nothing.
    pub(crate) fn delete(&mut self, id: Uuid, cx: &mut Context<Self>) {
        let CycleList::Loaded(list) = &self.list else {
            return;
        };
        let Some(name) = list.iter().find(|cycle| cycle.id == id).map(cycle_label) else {
            return;
        };
        if !self.deleting.insert(id) {
            return;
        }
        let backend_api = self.backend_api.clone();
        cx.spawn(async move |cycles, cx| {
            let result = backend_api.delete_cycle(&Delete { id }).await;
            // Fails only when the model is gone: nobody is left to show it to.
            let _ = cycles.update(cx, |cycles, cx| cycles.deleted(id, name, result, cx));
        })
        .detach();
        cx.notify();
    }

    /// Called as the create request goes out.
    pub(crate) fn creating(&mut self, id: Uuid, spread_id: Uuid, cx: &mut Context<Self>) {
        self.creating.insert(
            id,
            NewCycle {
                spread_id,
                confirmed: false,
                last_update: None,
            },
        );
        cx.notify();
    }

    pub(crate) fn create_failed(&mut self, id: Uuid, cx: &mut Context<Self>) {
        if self.creating.remove(&id).is_some() {
            cx.notify();
        }
    }

    /// The backend has made the cycle: fetched alone and put first, so the
    /// list does not blink through loading and a deletion under way keeps
    /// its answer.
    pub(crate) fn created(&mut self, id: Uuid, cx: &mut Context<Self>) {
        let Some(cycle) = self.creating.get_mut(&id) else {
            return;
        };
        cycle.confirmed = true;
        self.fetch(id, cx);
    }

    fn fetch(&self, id: Uuid, cx: &mut Context<Self>) {
        let backend_api = self.backend_api.clone();
        cx.spawn(async move |cycles, cx| {
            let result = backend_api.get_cycle(&GetCycle { id }).await;
            // Fails only when the model is gone: nobody is left to show it to.
            let _ = cycles.update(cx, |cycles, cx| cycles.fetched(id, result, cx));
        })
        .detach();
    }

    /// A list still loading or failed keeps the cycle waiting: the next
    /// load fetches it again if it lacks it. A failed fetch gives the cycle
    /// up to a load of the whole list, which the backend reads after making
    /// it; giving up keeps a failing fetch from repeating with every load.
    /// A cycle the backend no longer has was deleted meanwhile, as on `CycleDeleted`.
    fn fetched(
        &mut self,
        id: Uuid,
        result: Result<Option<Cycle>, ServiceError>,
        cx: &mut Context<Self>,
    ) {
        if !self.creating.contains_key(&id) {
            // Deleted meanwhile, or already brought by a load.
            return;
        }
        let mut cycle = match result {
            Ok(Some(cycle)) => cycle,
            Ok(None) => {
                self.creating.remove(&id);
                cx.notify();
                return;
            }
            Err(error) => {
                warn!(cycle = %id, %error, "fetching a new cycle failed");
                self.creating.remove(&id);
                self.reload(cx);
                return;
            }
        };
        let CycleList::Loaded(list) = &mut self.list else {
            return;
        };
        let Some(new) = self.creating.remove(&id) else {
            return;
        };
        if !list.iter().any(|listed| listed.id == id) {
            if let Some(update) = new.last_update {
                apply(&mut cycle, update);
            }
            list.insert(0, cycle);
        }
        cx.notify();
    }

    /// New cycles the load brought are done with; confirmed ones it lacks
    /// are fetched again.
    fn loaded(&mut self, result: Result<Vec<Cycle>, ServiceError>, cx: &mut Context<Self>) {
        self.list = match result {
            Ok(list) => CycleList::Loaded(newest_first(list)),
            Err(error) => {
                warn!(%error, "loading cycles failed");
                CycleList::Failed
            }
        };
        if let CycleList::Loaded(list) = &self.list {
            self.creating
                .retain(|id, _| !list.iter().any(|cycle| cycle.id == *id));
            let missing: Vec<Uuid> = self
                .creating
                .iter()
                .filter(|(_, cycle)| cycle.confirmed)
                .map(|(id, _)| *id)
                .collect();
            for id in missing {
                self.fetch(id, cx);
            }
        }
        cx.notify();
    }

    /// Removed here as well as on `CycleDeleted`: whichever comes first
    /// removes it, the other finds nothing, and a closed event stream does
    /// not leave the cycle on screen.
    fn deleted(
        &mut self,
        id: Uuid,
        name: String,
        result: Result<(), ServiceError>,
        cx: &mut Context<Self>,
    ) {
        self.deleting.remove(&id);
        match result {
            Ok(()) => {
                if let CycleList::Loaded(list) = &mut self.list {
                    list.retain(|cycle| cycle.id != id);
                }
            }
            Err(error) => {
                warn!(cycle = %id, %error, "deleting cycle failed");
                cx.emit(CyclesEvent::DeleteFailed { name });
            }
        }
        cx.notify();
    }

    /// A cycle the list lacks is ignored, unless it is one being created.
    /// Events before the list is loaded are dropped, though the backend may
    /// have read the list before them: a deletion or a final update in that
    /// gap stays unseen until the list is loaded again.
    fn service_event(&mut self, event: Event, cx: &mut Context<Self>) {
        let changed = match event {
            Event::CycleUpdated(update) => self.updated(update),
            Event::CycleDeleted(deleted) => {
                let was_new = self.creating.remove(&deleted.id).is_some();
                let listed = match &mut self.list {
                    CycleList::Loaded(list) => {
                        let count = list.len();
                        list.retain(|cycle| cycle.id != deleted.id);
                        list.len() != count
                    }
                    CycleList::Loading | CycleList::Failed => false,
                };
                was_new || listed
            }
        };
        if changed {
            cx.notify();
        }
    }

    /// Whether anything shown changed.
    fn updated(&mut self, update: CycleUpdated) -> bool {
        if let Some(new) = self.creating.get_mut(&update.id) {
            new.last_update = Some(update);
            return false;
        }
        let CycleList::Loaded(list) = &mut self.list else {
            return false;
        };
        list.iter_mut()
            .find(|cycle| cycle.id == update.id)
            .map(|cycle| apply(cycle, update))
            .is_some()
    }
}

/// The selected spread's unfinished cycle; none if it has none or several.
/// The cycles panel highlights it, the DOM shows its book.
pub(crate) fn selected_cycle(cycles: &[Cycle], spread_id: Option<Uuid>) -> Option<&Cycle> {
    let spread_id = spread_id?;
    let mut unfinished = cycles
        .iter()
        .filter(|cycle| cycle.spread_id == spread_id && cycle.status != CycleStatus::Finished);
    let cycle = unfinished.next()?;
    unfinished.next().is_none().then_some(cycle)
}

/// Cycles of one spread share its name, the creation time tells them apart.
pub(crate) fn cycle_label(cycle: &Cycle) -> String {
    format!("{} {}", cycle.name, cycle_created(cycle))
}

/// In local time.
pub(crate) fn cycle_created(cycle: &Cycle) -> String {
    cycle
        .created
        .with_timezone(&Local)
        .format("%d.%m.%y %H:%M")
        .to_string()
}

/// Whether an order buys or sells the spread: an entry goes the cycle's way,
/// an exit back. The cycles panel labels it, the DOM puts it on its row.
pub(crate) fn order_side(direction: TradeDirection, kind: OrderKind) -> TradeDirection {
    match (kind, direction) {
        (OrderKind::Open, direction) => direction,
        (OrderKind::TakeProfit | OrderKind::StopLoss, TradeDirection::Buy) => TradeDirection::Sell,
        (OrderKind::TakeProfit | OrderKind::StopLoss, TradeDirection::Sell) => TradeDirection::Buy,
    }
}

fn load(backend_api: &BackendAPI, cx: &mut Context<Cycles>) -> Task<()> {
    let backend_api = backend_api.clone();
    cx.spawn(async move |cycles, cx| {
        let result = backend_api.get_cycles().await;
        // Fails only when the model is gone: nobody is left to show it to.
        let _ = cycles.update(cx, |cycles, cx| cycles.loaded(result, cx));
    })
}

fn newest_first(mut list: Vec<Cycle>) -> Vec<Cycle> {
    list.sort_by(|a, b| b.created.cmp(&a.created).then_with(|| a.id.cmp(&b.id)));
    list
}

/// The event carries everything that changes; name, spread, direction and
/// formula never do. Every field is named, so a new one cannot be missed.
fn apply(cycle: &mut Cycle, update: CycleUpdated) {
    let CycleUpdated {
        id: _,
        assets,
        is_ready,
        status,
        groups,
        open_pnl,
        closed_pnl,
        timestamp: _,
    } = update;
    cycle.assets = assets;
    cycle.is_ready = is_ready;
    cycle.status = status;
    cycle.groups = groups;
    cycle.open_pnl = open_pnl;
    cycle.closed_pnl = closed_pnl;
}

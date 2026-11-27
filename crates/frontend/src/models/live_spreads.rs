use std::collections::HashMap;

use backend::api::si::{
    commands::SubscribeSpreads,
    events::{Event, SpreadUpdated},
};
use chrono::{DateTime, Utc};
use gpui_kit::*;
use rust_decimal::Decimal;
use tracing::{debug, warn};
use uuid::Uuid;

use crate::BackendAPI;

/// A panel that shows live spreads; each declares its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Watcher {
    Table,
    Chart,
}

/// A spread's state from its latest event.
pub(crate) struct LiveSpread {
    pub(crate) status: String,
    pub(crate) is_ready: bool,
    /// Every variable's value from the latest ready event without an error
    /// that carried it; one no such event carried is missing.
    pub(crate) variables: HashMap<String, Decimal>,
    /// When the latest ready event without an error came; `variables` are
    /// as of then: a variable it did not carry had not changed.
    pub(crate) values_at: Option<DateTime<Utc>>,
    timestamp: DateTime<Utc>,
}

/// Live state of the spreads the panels watch: the only reader of the SI
/// event stream and the only one who subscribes.
pub(crate) struct LiveSpreads {
    backend_api: BackendAPI,
    watched: HashMap<Watcher, Vec<Uuid>>,
    /// Every watched spread, sorted, without repeats.
    wanted: Vec<Uuid>,
    /// The set last sent to the backend; it starts with none.
    requested: Vec<Uuid>,
    /// One request at a time: the backend replaces the whole set, so two at
    /// once could leave the older one in place.
    is_subscribing: bool,
    spreads: HashMap<Uuid, LiveSpread>,
    _events_task: Task<()>,
}

impl LiveSpreads {
    pub(crate) fn new(backend_api: BackendAPI, cx: &mut Context<Self>) -> Self {
        let events_api = backend_api.clone();
        let events_task = cx.spawn(async move |live_spreads, cx| {
            while let Some(event) = events_api.next_si_event().await {
                if live_spreads
                    .update(cx, |live_spreads, cx| live_spreads.si_event(event, cx))
                    .is_err()
                {
                    return;
                }
            }
            warn!("SI event stream closed");
        });
        Self {
            backend_api,
            watched: HashMap::new(),
            wanted: Vec::new(),
            requested: Vec::new(),
            is_subscribing: false,
            spreads: HashMap::new(),
            _events_task: events_task,
        }
    }

    pub(crate) fn spread(&self, id: Uuid) -> Option<&LiveSpread> {
        self.spreads.get(&id)
    }

    /// Replaces `watcher`'s spreads. Spreads nobody watches any more are forgotten.
    pub(crate) fn watch(&mut self, watcher: Watcher, ids: Vec<Uuid>, cx: &mut Context<Self>) {
        if self.watched.get(&watcher) == Some(&ids) {
            return;
        }
        self.watched.insert(watcher, ids);
        self.wanted = union(self.watched.values());
        self.spreads
            .retain(|id, _| self.wanted.binary_search(id).is_ok());
        self.subscribe(cx);
        cx.notify();
    }

    /// Sends the wanted set unless it was sent already or a request is under
    /// way; the answer sends again if the set changed meanwhile.
    fn subscribe(&mut self, cx: &mut Context<Self>) {
        if self.is_subscribing || self.wanted == self.requested {
            return;
        }
        self.is_subscribing = true;
        self.requested = self.wanted.clone();
        let command = SubscribeSpreads {
            spreads: self.requested.clone(),
        };
        let backend_api = self.backend_api.clone();
        // Detached: the request runs on Tokio to the end anyway, and a task
        // must not drop itself by starting the next one.
        cx.spawn(async move |live_spreads, cx| {
            // The backend keeps the set and restores it on reconnect.
            if let Err(error) = backend_api.subscribe_si_spreads(&command).await {
                warn!(%error, "subscribing to SI spreads failed");
            }
            // Fails only when the model is gone: nobody watches any more.
            let _ = live_spreads.update(cx, |live_spreads, cx| {
                live_spreads.is_subscribing = false;
                live_spreads.subscribe(cx);
            });
        })
        .detach();
    }

    fn si_event(&mut self, event: Event, cx: &mut Context<Self>) {
        match event {
            Event::SpreadUpdated(update) => {
                // Late events of a spread just unsubscribed are dropped.
                if self.wanted.binary_search(&update.id).is_ok() && apply(&mut self.spreads, update)
                {
                    cx.notify();
                }
            }
            // What the panels do with a deleted spread is not decided yet.
            Event::SpreadDeleted(deleted) => debug!(spread = %deleted.id, "SI spread deleted"),
        }
    }
}

/// The ids of all sets, sorted, without repeats.
fn union<'a>(sets: impl IntoIterator<Item = &'a Vec<Uuid>>) -> Vec<Uuid> {
    let mut ids: Vec<Uuid> = sets.into_iter().flatten().copied().collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Keeps the update unless it is older than the one kept; `false` if dropped.
/// An event carries only the variables that changed: they are merged into
/// the kept ones, and only if it is ready and has no error.
fn apply(spreads: &mut HashMap<Uuid, LiveSpread>, update: SpreadUpdated) -> bool {
    let SpreadUpdated {
        id,
        is_ready,
        status,
        variables,
        eval_error,
        timestamp,
        ..
    } = update;
    let live = spreads.entry(id).or_insert_with(|| LiveSpread {
        status: String::new(),
        is_ready: false,
        variables: HashMap::new(),
        values_at: None,
        timestamp,
    });
    if timestamp < live.timestamp {
        return false;
    }
    live.status = status;
    live.is_ready = is_ready;
    live.timestamp = timestamp;
    if is_ready && eval_error.is_none() {
        live.variables.extend(variables);
        live.values_at = Some(timestamp);
    }
    true
}

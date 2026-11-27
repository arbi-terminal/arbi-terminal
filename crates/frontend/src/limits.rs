//! The user's limits on the total entry quantity of a cycle, by spread, kept
//! in the settings. A new cycle takes its spread's limit and keeps it: a
//! later change does not affect it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::warn;
use uuid::Uuid;

use crate::{BackendAPI, persistence};

const LIMITS_KEY: &str = "limits";
/// Lots, for a spread the user set no limit for.
const DEFAULT_LIMIT: u32 = 10;

/// The spread's name is kept for the settings list: the list has no spreads
/// of its own to name them by.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct SpreadLimit {
    pub(crate) name: String,
    /// Whole lots, above zero.
    pub(crate) limit: u32,
}

#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Limits(BTreeMap<Uuid, SpreadLimit>);

impl Limits {
    pub(crate) fn limit(&self, spread_id: Uuid) -> u32 {
        self.0
            .get(&spread_id)
            .map_or(DEFAULT_LIMIT, |spread| spread.limit)
    }

    /// A limit the user set is kept even when it equals the default: the
    /// settings list shows what was set.
    pub(crate) fn set(&mut self, spread_id: Uuid, name: &str, limit: u32) {
        self.0.insert(
            spread_id,
            SpreadLimit {
                name: name.to_owned(),
                limit,
            },
        );
    }

    pub(crate) fn remove(&mut self, spread_id: Uuid) {
        self.0.remove(&spread_id);
    }

    /// By name, for the settings list.
    pub(crate) fn by_name(&self) -> Vec<(Uuid, &SpreadLimit)> {
        let mut limits: Vec<_> = self.0.iter().map(|(id, spread)| (*id, spread)).collect();
        limits.sort_by(|(a_id, a), (b_id, b)| a.name.cmp(&b.name).then(a_id.cmp(b_id)));
        limits
    }
}

pub(crate) fn parse(text: &str) -> Option<u32> {
    text.trim().parse::<u32>().ok().filter(|limit| *limit > 0)
}

/// No limits when nothing is saved or the saved value is unreadable. An
/// unreadable spread is skipped, not the whole list.
pub(crate) async fn load(backend_api: &BackendAPI) -> Limits {
    let saved: BTreeMap<String, serde_json::Value> = persistence::load(backend_api, LIMITS_KEY)
        .await
        .unwrap_or_default();
    let mut limits = Limits::default();
    for (id, value) in saved {
        let parsed = id
            .parse::<Uuid>()
            .ok()
            .zip(serde_json::from_value::<SpreadLimit>(value).ok())
            .filter(|(_, spread)| spread.limit > 0);
        match parsed {
            Some((id, spread)) => {
                limits.0.insert(id, spread);
            }
            None => warn!("saved spread limit unreadable, skipped"),
        }
    }
    limits
}

pub(crate) async fn save(backend_api: &BackendAPI, limits: &Limits) {
    persistence::save(backend_api, LIMITS_KEY, limits).await;
}

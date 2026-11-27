use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{collection::CollectionId, sort::Sort};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum View {
    Compact,
    Full,
}

/// What the user changed in one collection's table, kept on this side: the
/// backend's `display_settings` widths are tuned to the web's fonts, not ours.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct UserDisplaySettings {
    /// By view, then by field; in rem, so they follow the font size like the defaults.
    #[serde(default)]
    widths: HashMap<View, HashMap<String, f32>>,
    /// By view; `None` is sorting turned off, a missing view is no choice yet.
    #[serde(default)]
    sorts: HashMap<View, Option<Sort>>,
}

impl UserDisplaySettings {
    /// Where a collection's settings are kept between runs. Own and public ids
    /// never clash, so the source is not in the key; `my-spreads` is the web's name.
    pub(super) fn key(collection_id: CollectionId) -> String {
        let name = match collection_id {
            CollectionId::Public(id) | CollectionId::Mine(id) => id.to_string(),
            CollectionId::MySpreads => "my-spreads".to_owned(),
        };
        format!("spreads_browser.user_display_settings.{name}")
    }

    pub(super) fn widths(&self, view: View) -> HashMap<String, f32> {
        self.widths.get(&view).cloned().unwrap_or_default()
    }

    pub(super) fn set_width(&mut self, view: View, field: String, rem: f32) {
        self.widths.entry(view).or_default().insert(field, rem);
    }

    /// The user's choice, `default` until there is one.
    pub(super) fn sort<'a>(&'a self, view: View, default: Option<&'a Sort>) -> Option<&'a Sort> {
        match self.sorts.get(&view) {
            Some(chosen) => chosen.as_ref(),
            None => default,
        }
    }

    pub(super) fn set_sort(&mut self, view: View, sort: Option<Sort>) {
        self.sorts.insert(view, sort);
    }
}

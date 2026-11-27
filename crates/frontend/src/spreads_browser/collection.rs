use std::rc::Rc;

use backend::api::si::results::Collection;
use gpui_kit::SharedString;
use rust_i18n::t;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    Public,
    Mine,
}

impl Source {
    /// In tab order; `index` is the position here.
    pub(super) const ALL: [Self; 2] = [Self::Public, Self::Mine];

    pub(super) fn index(self) -> usize {
        match self {
            Self::Public => 0,
            Self::Mine => 1,
        }
    }
}

/// What the picker chose. `MySpreads` is all the user's spreads: a collection
/// without an id, on the Mine tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CollectionId {
    Public(Uuid),
    Mine(Uuid),
    MySpreads,
}

impl CollectionId {
    /// A collection from `source`'s list.
    pub(super) fn listed(source: Source, id: Uuid) -> Self {
        match source {
            Source::Public => Self::Public(id),
            Source::Mine => Self::Mine(id),
        }
    }

    pub(super) fn source(self) -> Source {
        match self {
            Self::Public(_) => Source::Public,
            Self::Mine(_) | Self::MySpreads => Source::Mine,
        }
    }

    /// The id in the source's list; `MySpreads` is not in any list.
    pub(super) fn listed_id(self) -> Option<Uuid> {
        match self {
            Self::Public(id) | Self::Mine(id) => Some(id),
            Self::MySpreads => None,
        }
    }
}

/// Translated when drawn, never kept in state.
pub(super) fn my_spreads_name() -> SharedString {
    t!("SpreadsBrowser.my_spreads").to_string().into()
}

/// One tab's collections, sorted by `index`, then by name.
#[derive(Clone)]
pub(super) enum Collections {
    Loading,
    Failed,
    Loaded(Rc<[Collection]>),
}

impl Collections {
    pub(super) fn loaded(mut list: Vec<Collection>) -> Self {
        list.sort_by(|a, b| a.index.cmp(&b.index).then_with(|| a.name.cmp(&b.name)));
        Self::Loaded(list.into())
    }

    /// `None` also while not loaded.
    pub(super) fn find(&self, id: Uuid) -> Option<&Collection> {
        match self {
            Self::Loaded(list) => list.iter().find(|collection| collection.id == id),
            Self::Loading | Self::Failed => None,
        }
    }
}

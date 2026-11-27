use gpui_kit::{
    component::{
        ActiveTheme as _, IndexPath,
        list::{ListDelegate, ListState},
        searchable_list::SearchableListItemElement,
    },
    *,
};
use rust_i18n::t;

use super::collection::{CollectionId, Collections, Source, my_spreads_name};

struct CollectionRow {
    collection_id: CollectionId,
    /// `None` for `MySpreads`: its name is translated when drawn.
    name: Option<SharedString>,
}

impl CollectionRow {
    fn name(&self) -> SharedString {
        self.name.clone().unwrap_or_else(my_spreads_name)
    }
}

/// The kit list's delegate for one tab's collections, filtered by the search.
pub(super) struct CollectionsDelegate {
    tab: Source,
    collections: Collections,
    selected: Option<CollectionId>,
    query: String,
    /// The rows that match `query`.
    rows: Vec<CollectionRow>,
}

impl CollectionsDelegate {
    pub(super) fn new() -> Self {
        Self {
            tab: Source::Public,
            collections: Collections::Loading,
            selected: None,
            query: String::new(),
            rows: Vec::new(),
        }
    }

    /// The search stays: it applies to whichever tab is shown.
    pub(super) fn show(
        &mut self,
        tab: Source,
        collections: Collections,
        selected: Option<CollectionId>,
    ) {
        self.tab = tab;
        self.collections = collections;
        self.selected = selected;
        self.filter();
    }

    pub(super) fn collection_id(&self, index: IndexPath) -> Option<CollectionId> {
        self.rows.get(index.row).map(|row| row.collection_id)
    }

    /// The first match of a search, as the kit highlights while typing; without
    /// a search, the selected collection's row.
    pub(super) fn highlighted_index(&self) -> Option<IndexPath> {
        let row_ix = if self.query.is_empty() {
            self.rows
                .iter()
                .position(|row| Some(row.collection_id) == self.selected)
        } else {
            (!self.rows.is_empty()).then_some(0)
        };
        row_ix.map(IndexPath::new)
    }

    fn filter(&mut self) {
        self.rows = rows(self.tab, &self.collections)
            .into_iter()
            .filter(|row| matches_query(&row.name(), &self.query))
            .collect();
    }
}

fn rows(tab: Source, collections: &Collections) -> Vec<CollectionRow> {
    let Collections::Loaded(list) = collections else {
        return Vec::new();
    };
    let my_spreads = (tab == Source::Mine).then_some(CollectionRow {
        collection_id: CollectionId::MySpreads,
        name: None,
    });
    let listed = list.iter().map(|collection| CollectionRow {
        collection_id: CollectionId::listed(tab, collection.id),
        name: Some(collection.name.clone().into()),
    });
    my_spreads.into_iter().chain(listed).collect()
}

fn matches_query(name: &str, query: &str) -> bool {
    name.to_lowercase().contains(&query.to_lowercase())
}

impl ListDelegate for CollectionsDelegate {
    type Item = SearchableListItemElement;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.query = query.to_owned();
        self.filter();
        cx.notify();
        Task::ready(())
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.rows.len()
    }

    fn loading(&self, _: &App) -> bool {
        matches!(self.collections, Collections::Loading)
    }

    fn render_item(
        &mut self,
        index: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<SearchableListItemElement> {
        let row = self.rows.get(index.row)?;
        // The list gives every row one height, so a long name must not wrap.
        Some(
            SearchableListItemElement::new(index.row)
                .px_2()
                .checked(Some(row.collection_id) == self.selected)
                .child(div().truncate().child(row.name())),
        )
    }

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let (text, color) = match &self.collections {
            Collections::Failed => (t!("SpreadsBrowser.collections_failed"), theme.danger),
            Collections::Loading | Collections::Loaded(_) if self.query.is_empty() => {
                (t!("SpreadsBrowser.no_collections"), theme.muted_foreground)
            }
            Collections::Loading | Collections::Loaded(_) => (
                t!("SpreadsBrowser.no_collections_found"),
                theme.muted_foreground,
            ),
        };
        div()
            .px_3()
            .py_2()
            .text_sm()
            .text_color(color)
            .child(text.to_string())
    }

    /// The list keeps the highlighted row itself.
    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }
}

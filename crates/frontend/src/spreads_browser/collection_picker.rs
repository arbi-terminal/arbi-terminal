use std::time::Duration;

use backend::api::si::{errors::Error as SIError, results::Collection};
use gpui_kit::{
    base::actions::Confirm,
    component::{
        Disableable as _, IconName, IndexPath, Sizable as _,
        button::{Button, ButtonVariants as _},
        list::{List, ListEvent, ListState},
        popover::Popover,
        tab::{Tab, TabBar},
        v_flex,
    },
    *,
};
use rust_i18n::t;
use tracing::warn;

use super::{
    collection::{CollectionId, Collections, Source, my_spreads_name},
    collections_delegate::CollectionsDelegate,
};
use crate::BackendAPI;

const WIDTH: Rems = rems(18.);
const LIST_MAX_HEIGHT: Rems = rems(20.);

/// SI answers «not authenticated» until its session starts, right after launch.
const RETRIES: usize = 3;
const RETRY_DELAY: Duration = Duration::from_secs(1);

/// `MySpreads` has no display settings of its own: all variables by name.
const MY_SPREADS_DISPLAY_SETTINGS: &str = "{}";

struct Selected {
    id: CollectionId,
    /// `None` for `MySpreads`: its name is translated when drawn. Kept, since
    /// the list is gone while it reloads.
    name: Option<SharedString>,
}

pub(super) enum CollectionPickerEvent {
    /// Also when the same collection is chosen again.
    Selected {
        id: CollectionId,
        display_settings: String,
    },
    /// The selected collection is not in the reloaded list: none is selected.
    Removed,
}

/// The collection dropdown in the spreads panel header: a tab per source,
/// a refresh button beside the tabs, the shown tab's searchable list below.
pub(super) struct CollectionPicker {
    backend_api: BackendAPI,
    public: Collections,
    mine: Collections,
    selected: Option<Selected>,
    tab: Source,
    is_open: bool,
    list: Entity<ListState<CollectionsDelegate>>,
    _list_subscription: Subscription,
    _load_tasks: Vec<Task<()>>,
}

impl EventEmitter<CollectionPickerEvent> for CollectionPicker {}

impl CollectionPicker {
    pub(super) fn new(
        backend_api: BackendAPI,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let list =
            cx.new(|cx| ListState::new(CollectionsDelegate::new(), window, cx).searchable(true));
        let list_subscription = cx.subscribe_in(
            &list,
            window,
            |picker, _, event: &ListEvent, window, cx| match event {
                ListEvent::Confirm(index) => picker.collection_confirmed(*index, window, cx),
                ListEvent::Select(_) | ListEvent::Cancel => {}
            },
        );
        let mut picker = Self {
            backend_api,
            public: Collections::Loading,
            mine: Collections::Loading,
            selected: None,
            tab: Source::Public,
            is_open: false,
            list,
            _list_subscription: list_subscription,
            _load_tasks: Vec::new(),
        };
        picker.reload(window, cx);
        picker
    }

    fn selected_id(&self) -> Option<CollectionId> {
        self.selected.as_ref().map(|selected| selected.id)
    }

    fn collections(&self, source: Source) -> &Collections {
        match source {
            Source::Public => &self.public,
            Source::Mine => &self.mine,
        }
    }

    fn is_loading(&self) -> bool {
        Source::ALL
            .iter()
            .any(|source| matches!(self.collections(*source), Collections::Loading))
    }

    /// Replacing the tasks cancels the previous loads, so a stale answer cannot land.
    fn reload(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.public = Collections::Loading;
        self.mine = Collections::Loading;
        self._load_tasks = Source::ALL
            .iter()
            .map(|source| self.load(*source, window, cx))
            .collect();
        self.show_collections(window, cx);
        cx.notify();
    }

    fn load(&self, source: Source, window: &mut Window, cx: &mut Context<Self>) -> Task<()> {
        let backend_api = self.backend_api.clone();
        cx.spawn_in(window, async move |picker, cx| {
            let mut retries = RETRIES;
            let result = loop {
                let answer = match source {
                    Source::Public => backend_api.get_si_public_collections().await,
                    Source::Mine => backend_api.get_si_collections().await,
                };
                match answer {
                    Err(SIError::NotAuthenticated) if retries > 0 => {
                        retries -= 1;
                        cx.background_executor().timer(RETRY_DELAY).await;
                    }
                    answer => break answer,
                }
            };
            // Fails only when the panel is gone: nobody is left to show it to.
            let _ = picker.update(cx, |picker, cx| picker.loaded(source, result, cx));
            // Also fails without a window; opening the picker shows them then.
            let _ = picker.update_in(cx, |picker, window, cx| {
                if source == picker.tab {
                    picker.show_collections(window, cx);
                }
            });
        })
    }

    fn loaded(
        &mut self,
        source: Source,
        result: Result<Vec<Collection>, SIError>,
        cx: &mut Context<Self>,
    ) {
        let collections = match result {
            Ok(list) => Collections::loaded(list),
            Err(error) => {
                warn!(?source, %error, "loading SI collections failed");
                Collections::Failed
            }
        };
        if let Some(selected) = self.selected.take() {
            self.selected = kept_selection(selected, source, &collections);
            if self.selected.is_none() {
                cx.emit(CollectionPickerEvent::Removed);
            }
        }
        match source {
            Source::Public => self.public = collections,
            Source::Mine => self.mine = collections,
        }
        cx.notify();
    }

    /// Hands the shown tab's collections to the list and highlights a row: the
    /// list keeps the highlight by position, which new rows make stale.
    fn show_collections(&self, window: &mut Window, cx: &mut Context<Self>) {
        let collections = self.collections(self.tab).clone();
        let selected = self.selected_id();
        self.list.update(cx, |list, cx| {
            list.delegate_mut().show(self.tab, collections, selected);
            let index = list.delegate().highlighted_index();
            list.set_selected_index(index, window, cx);
            list.scroll_to_item(index.unwrap_or_default(), ScrollStrategy::Top, window, cx);
        });
    }

    fn show_tab(&mut self, tab: Source, window: &mut Window, cx: &mut Context<Self>) {
        self.tab = tab;
        self.show_collections(window, cx);
        cx.notify();
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tab = self
            .selected_id()
            .map_or(Source::Public, CollectionId::source);
        self.is_open = true;
        self.show_tab(tab, window, cx);
    }

    /// The search is cleared here, not on opening: the list scrolls to the top
    /// some time after a search, which would undo the scroll to the selection.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_open = false;
        self.list
            .update(cx, |list, cx| list.set_query("", window, cx));
        cx.notify();
    }

    fn collection_confirmed(
        &mut self,
        index: IndexPath,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(id) = self.list.read(cx).delegate().collection_id(index) {
            self.select(id, cx);
            self.close(window, cx);
        }
    }

    fn select(&mut self, id: CollectionId, cx: &mut Context<Self>) {
        let (name, display_settings) = match id.listed_id() {
            None => (None, MY_SPREADS_DISPLAY_SETTINGS.to_owned()),
            Some(listed_id) => {
                let Some(collection) = self.collections(id.source()).find(listed_id) else {
                    return;
                };
                (
                    Some(collection.name.clone().into()),
                    collection.display_settings.clone(),
                )
            }
        };
        self.selected = Some(Selected { id, name });
        cx.emit(CollectionPickerEvent::Selected {
            id,
            display_settings,
        });
    }

    fn label(&self) -> SharedString {
        match &self.selected {
            Some(selected) => selected.name.clone().unwrap_or_else(my_spreads_name),
            None => t!("SpreadsBrowser.select_collection").to_string().into(),
        }
    }

    fn tabs(&self, cx: &mut Context<Self>) -> TabBar {
        TabBar::new("collection-tabs")
            .underline()
            .small()
            .w_full()
            .pl_3()
            .pr_2()
            .selected_index(self.tab.index())
            .children(
                Source::ALL
                    .iter()
                    .map(|source| Tab::new().label(source_label(*source))),
            )
            .on_click(cx.listener(|picker, ix: &usize, window, cx| {
                if let Some(source) = Source::ALL.get(*ix) {
                    picker.show_tab(*source, window, cx);
                }
            }))
            .suffix(
                Button::new("refresh-collections")
                    .ghost()
                    .xsmall()
                    .icon(IconName::RefreshCw)
                    .tooltip(t!("SpreadsBrowser.refresh").to_string())
                    .disabled(self.is_loading())
                    .on_click(cx.listener(|picker, _, window, cx| picker.reload(window, cx))),
            )
    }
}

impl Render for CollectionPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = v_flex()
            // A loading list leaves Enter to the popover, which would close on it.
            .on_action(|_: &Confirm, _, _| {})
            .child(self.tabs(cx))
            .child(
                List::new(&self.list)
                    .search_placeholder(t!("SpreadsBrowser.search_collections").to_string())
                    .p_1()
                    .max_h(LIST_MAX_HEIGHT),
            );
        Popover::new("collection-picker")
            .open(self.is_open)
            .track_focus(&self.list.focus_handle(cx))
            .on_open_change(cx.listener(|picker, open: &bool, window, cx| {
                if *open {
                    picker.open(window, cx);
                } else {
                    picker.close(window, cx);
                }
            }))
            .trigger(
                Button::new("collection-picker-trigger")
                    .ghost()
                    .small()
                    .label(self.label())
                    .dropdown_caret(true),
            )
            .w(WIDTH)
            .p_0()
            .child(content)
    }
}

/// The selection after `source`'s collections arrive: the same collection
/// with its current name, or nothing if the new list lacks it. A failed load,
/// another tab's list or `MySpreads` (in no list) leaves it as is.
fn kept_selection(
    selected: Selected,
    source: Source,
    collections: &Collections,
) -> Option<Selected> {
    if selected.id.source() != source || !matches!(collections, Collections::Loaded(_)) {
        return Some(selected);
    }
    let Some(listed_id) = selected.id.listed_id() else {
        return Some(selected);
    };
    collections.find(listed_id).map(|collection| Selected {
        id: selected.id,
        name: Some(collection.name.clone().into()),
    })
}

fn source_label(source: Source) -> String {
    match source {
        Source::Public => t!("SpreadsBrowser.public"),
        Source::Mine => t!("SpreadsBrowser.mine"),
    }
    .to_string()
}

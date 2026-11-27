use std::rc::Rc;

use backend::api::si::{
    errors::Error as SIError,
    queries::{GetPublicSpreads, GetSpreads},
    results::Spread,
};
use futures::join;
use gpui_kit::{
    component::{
        ActiveTheme as _, IconName, Selectable as _, Sizable as _,
        button::{Button, ButtonGroup, ButtonVariants as _},
        h_flex,
        table::{DataTable, TableEvent, TableState},
    },
    *,
};
use rust_i18n::t;
use tracing::warn;
use uuid::Uuid;

use super::{
    collection::CollectionId,
    collection_picker::{CollectionPicker, CollectionPickerEvent},
    display_settings::NAME_FIELD,
    sort::Sort,
    spread_table::SpreadTable,
    spreads_delegate::{Shown, SpreadsDelegate},
    user_display_settings::{UserDisplaySettings, View},
};
use crate::{
    BackendAPI,
    components::Frame,
    models::{LiveSpreads, SelectedSpread, Watcher},
    persistence,
};

enum Spreads {
    Loading,
    Failed,
    Loaded(Rc<SpreadTable>),
}

/// Everything here lives as long as the selection: choosing another collection
/// drops it all and cancels its spreads load; choosing the same one again keeps
/// the user's display settings and the parameter.
struct ShownCollection {
    id: CollectionId,
    /// As they were when chosen; a refresh of the collections does not change them.
    display_settings: String,
    /// `None` until loaded from persistence.
    user_display_settings: Option<UserDisplaySettings>,
    /// The user's choice for the compact view.
    parameter: Option<String>,
    spreads: Spreads,
    _spreads_task: Task<()>,
}

/// The spreads panel: picks a collection (public or own) and lists its spreads.
pub(crate) struct SpreadsBrowser {
    backend_api: BackendAPI,
    collection_picker: Entity<CollectionPicker>,
    shown_collection: Option<ShownCollection>,
    /// Kept when another collection is chosen, as is the selected spread.
    view: View,
    selected_spread: Entity<SelectedSpread>,
    live_spreads: Entity<LiveSpreads>,
    table_state: Entity<TableState<SpreadsDelegate>>,
    _collection_picker_subscription: Subscription,
    _table_subscription: Subscription,
    _selected_spread_changed: Subscription,
    _live_spreads_changed: Subscription,
}

impl SpreadsBrowser {
    pub(crate) fn new(
        backend_api: BackendAPI,
        selected_spread: Entity<SelectedSpread>,
        live_spreads: Entity<LiveSpreads>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let on_parameter =
            Rc::new(cx.listener(|browser, field: &str, _, cx| browser.parameter_chosen(field, cx)));
        let on_sort =
            Rc::new(cx.listener(|browser, sort: &Option<Sort>, _, cx| {
                browser.sort_chosen(sort.clone(), cx)
            }));
        let delegate = SpreadsDelegate::new(live_spreads.clone(), on_parameter, on_sort);
        let table_state = cx.new(|cx| {
            TableState::new(delegate, window, cx)
                .col_movable(false)
                .col_selectable(false)
                // Around the ends a key's direction could not be told from the rows.
                .loop_selection(false)
        });
        let table_subscription = cx.subscribe(
            &table_state,
            |browser, _, event: &TableEvent, cx| match event {
                TableEvent::ColumnWidthsChanged(widths) => browser.columns_resized(widths, cx),
                TableEvent::SelectRow(row_ix) => browser.row_selected(*row_ix, cx),
                // Esc in the kit table clears the highlight; the selected spread stays.
                TableEvent::ClearSelection => browser.show_selected_spread(cx),
                _ => {}
            },
        );
        let selected_spread_changed = cx.observe(&selected_spread, |browser, _, cx| {
            browser.show_selected_spread(cx)
        });
        // The table draws live values itself; it only needs drawing again.
        let live_spreads_changed = cx.observe(&live_spreads, |browser, _, cx| {
            browser.table_state.update(cx, |_, cx| cx.notify())
        });
        let collection_picker = cx.new(|cx| CollectionPicker::new(backend_api.clone(), window, cx));
        let collection_picker_subscription =
            cx.subscribe(&collection_picker, |browser, _, event, cx| match event {
                CollectionPickerEvent::Selected {
                    id,
                    display_settings,
                } => browser.collection_selected(*id, display_settings.clone(), cx),
                CollectionPickerEvent::Removed => browser.collection_removed(cx),
            });
        Self {
            backend_api,
            collection_picker,
            shown_collection: None,
            view: View::Compact,
            selected_spread,
            live_spreads,
            table_state,
            _collection_picker_subscription: collection_picker_subscription,
            _table_subscription: table_subscription,
            _selected_spread_changed: selected_spread_changed,
            _live_spreads_changed: live_spreads_changed,
        }
    }

    /// Loads the spreads again even when the same collection is chosen.
    fn collection_selected(
        &mut self,
        id: CollectionId,
        display_settings: String,
        cx: &mut Context<Self>,
    ) {
        let (user_display_settings, parameter) = match self.shown_collection.take() {
            Some(old) if old.id == id => (old.user_display_settings, old.parameter),
            _ => (None, None),
        };
        let spreads_task = self.load_spreads(id, user_display_settings.is_none(), cx);
        self.shown_collection = Some(ShownCollection {
            id,
            display_settings,
            user_display_settings,
            parameter,
            spreads: Spreads::Loading,
            _spreads_task: spreads_task,
        });
        self.watch_rows(cx);
        cx.notify();
    }

    fn collection_removed(&mut self, cx: &mut Context<Self>) {
        self.shown_collection = None;
        self.watch_rows(cx);
        cx.notify();
    }

    /// The user's display settings are loaded with the first spreads only: later the
    /// ones in memory are the newest.
    fn load_spreads(
        &self,
        collection_id: CollectionId,
        load_user_display_settings: bool,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let backend_api = self.backend_api.clone();
        cx.spawn(async move |browser, cx| {
            let spreads = request_spreads(&backend_api, collection_id);
            let user_display_settings = async {
                if !load_user_display_settings {
                    return None;
                }
                let key = UserDisplaySettings::key(collection_id);
                Some(
                    persistence::load(&backend_api, &key)
                        .await
                        .unwrap_or_default(),
                )
            };
            let (result, user_display_settings) = join!(spreads, user_display_settings);
            // Fails only when the panel is gone: nobody is left to show it to.
            let _ = browser.update(cx, |browser, cx| {
                browser.spreads_loaded(result, user_display_settings, cx)
            });
        })
    }

    fn spreads_loaded(
        &mut self,
        result: Result<Vec<Spread>, SIError>,
        user_display_settings: Option<UserDisplaySettings>,
        cx: &mut Context<Self>,
    ) {
        let Some(shown) = &mut self.shown_collection else {
            return;
        };
        if user_display_settings.is_some() {
            shown.user_display_settings = user_display_settings;
        }
        shown.spreads = match result {
            Ok(spreads) => {
                Spreads::Loaded(Rc::new(SpreadTable::new(&shown.display_settings, spreads)))
            }
            Err(error) => {
                warn!(collection = ?shown.id, %error, "loading SI spreads failed");
                Spreads::Failed
            }
        };
        // A new list starts at the top, with no row of the old one highlighted;
        // `show_table` then scrolls to the selected spread if the list has it.
        self.table_state.update(cx, |state, cx| {
            state.scroll_to_row(0, cx);
            state.clear_selection(cx);
        });
        self.watch_rows(cx);
        self.show_table(cx);
    }

    /// Live state for the rows shown, none while loading or after a failure.
    fn watch_rows(&self, cx: &mut Context<Self>) {
        let ids: Vec<Uuid> = self
            .loaded_table()
            .map(|table| table.rows.iter().map(|row| row.spread.id).collect())
            .unwrap_or_default();
        self.live_spreads.update(cx, |live_spreads, cx| {
            live_spreads.watch(Watcher::Table, ids, cx)
        });
    }

    /// Sorts the loaded spreads by their values now and hands them to the table
    /// with the shown parameter: the user's choice if the table has it, else the
    /// first column. A sort by a column this view does not show is not applied.
    fn show_table(&mut self, cx: &mut Context<Self>) {
        let view = self.view;
        if let Some(ShownCollection {
            spreads: Spreads::Loaded(table),
            parameter,
            user_display_settings,
            ..
        }) = &mut self.shown_collection
        {
            let user_display_settings = user_display_settings.get_or_insert_default();
            let parameter = parameter
                .as_deref()
                .and_then(|field| table.column(field))
                .or_else(|| table.columns.first())
                .cloned();
            let is_shown = |field: &str| {
                field == NAME_FIELD
                    || match view {
                        View::Compact => parameter.as_ref().is_some_and(|it| it.field == field),
                        View::Full => table.column(field).is_some(),
                    }
            };
            let sort = user_display_settings
                .sort(view, table.default_sort.as_ref())
                .filter(|sort| is_shown(&sort.field))
                .cloned();
            let live_spreads = self.live_spreads.read(cx);
            let sorted = Rc::new(table.sorted(sort.as_ref(), |row, field| {
                let live = live_spreads.spread(row.spread.id);
                row.value(live.map(|live| &live.variables), field)
            }));
            *table = sorted.clone();
            let shown = Shown {
                view,
                table: sorted,
                sort,
                parameter,
                widths: user_display_settings.widths(view),
            };
            self.table_state
                .update(cx, |state, cx| SpreadsDelegate::show(state, shown, cx));
            self.show_selected_spread(cx);
        }
        cx.notify();
    }

    /// Sorting by the old parameter moves to the new one. The same parameter
    /// again must not turn the collection's sort into the user's.
    fn parameter_chosen(&mut self, field: &str, cx: &mut Context<Self>) {
        let moved_sort = self
            .table_state
            .read(cx)
            .delegate()
            .sort()
            .filter(|sort| sort.field != NAME_FIELD && sort.field != field)
            .map(|sort| Sort {
                field: field.to_owned(),
                direction: sort.direction,
            });
        if let Some(shown) = &mut self.shown_collection {
            shown.parameter = Some(field.to_owned());
        }
        if moved_sort.is_some() {
            self.set_sort(moved_sort, cx);
        }
        self.show_table(cx);
    }

    /// The list is shown from its start, wherever the selected spread moved.
    fn sort_chosen(&mut self, sort: Option<Sort>, cx: &mut Context<Self>) {
        self.set_sort(sort, cx);
        self.show_table(cx);
        self.table_state
            .update(cx, |state, cx| state.scroll_to_row(0, cx));
    }

    fn set_sort(&mut self, sort: Option<Sort>, cx: &mut Context<Self>) {
        // Not over settings still loading.
        if let Some(ShownCollection {
            user_display_settings: Some(user_display_settings),
            ..
        }) = &mut self.shown_collection
        {
            user_display_settings.set_sort(self.view, sort);
        }
        self.save_user_display_settings(cx);
    }

    fn loaded_table(&self) -> Option<&Rc<SpreadTable>> {
        match &self.shown_collection {
            Some(ShownCollection {
                spreads: Spreads::Loaded(table),
                ..
            }) => Some(table),
            _ => None,
        }
    }

    /// A click or a key in the table chooses the spread for the whole app. Only a
    /// key can reach a row not ready to trade, and it goes on to a ready one.
    /// The selected spread need not be ready: a cycle's is highlighted as it is,
    /// and the highlight is reported here too.
    fn row_selected(&mut self, row_ix: usize, cx: &mut Context<Self>) {
        let from = self.selected_row_ix(cx);
        let Some(table) = self.loaded_table() else {
            return;
        };
        let Some(row) = table.rows.get(row_ix) else {
            return;
        };
        if !row.is_ready_to_trade && from != Some(row_ix) {
            match table.nearest_ready_ix(from, row_ix) {
                Some(ready_ix) => self.move_highlight(from, ready_ix, cx),
                None => self.show_selected_spread(cx),
            }
            return;
        }
        let spread = row.spread.clone();
        self.selected_spread
            .update(cx, |selected_spread, cx| selected_spread.select(spread, cx));
    }

    /// The selected spread's row, if this collection has it.
    fn selected_row_ix(&self, cx: &App) -> Option<usize> {
        let id = self.selected_spread.read(cx).id()?;
        self.loaded_table()?
            .rows
            .iter()
            .position(|row| row.spread.id == id)
    }

    /// Scrolls as the kit does for its own keys: just enough to show the row.
    fn move_highlight(&self, from: Option<usize>, row_ix: usize, cx: &mut Context<Self>) {
        let strategy = if from.is_none_or(|from| row_ix > from) {
            ScrollStrategy::Bottom
        } else {
            ScrollStrategy::Top
        };
        self.table_state.update(cx, |state, cx| {
            state.set_selected_row(row_ix, cx);
            state
                .vertical_scroll_handle
                .scroll_to_item(row_ix, strategy);
        });
    }

    /// Highlights the selected spread's row, or none if this collection lacks it,
    /// as soon as it is chosen, loaded or not. Setting the row reports it back
    /// through `row_selected`: a loaded spread ignores it; one still loading,
    /// failed or missing takes the table's copy, and the fetch's answer is dropped.
    fn show_selected_spread(&mut self, cx: &mut Context<Self>) {
        let row_ix = self.selected_row_ix(cx);
        self.table_state.update(cx, |state, cx| match row_ix {
            Some(row_ix) if state.selected_row() != Some(row_ix) => {
                state.set_selected_row(row_ix, cx);
                state.scroll_to_row(row_ix, cx);
            }
            None if state.selected_row().is_some() => state.clear_selection(cx),
            _ => {}
        });
    }

    /// The kit has already applied the widths; they are only remembered.
    fn columns_resized(&mut self, widths: &[Pixels], cx: &mut Context<Self>) {
        let rem = cx.theme().font_size;
        let delegate = self.table_state.read(cx).delegate();
        let rem_widths: Vec<(String, f32)> = widths
            .iter()
            .enumerate()
            .filter_map(|(col_ix, &width)| Some((delegate.field(col_ix)?.to_owned(), width / rem)))
            .collect();
        let view = self.view;
        // Not over settings still loading.
        let Some(ShownCollection {
            user_display_settings: Some(user_display_settings),
            ..
        }) = &mut self.shown_collection
        else {
            return;
        };
        for (field, width) in rem_widths {
            user_display_settings.set_width(view, field, width);
        }
        self.save_user_display_settings(cx);
    }

    fn save_user_display_settings(&self, cx: &mut Context<Self>) {
        let Some(ShownCollection {
            id,
            user_display_settings: Some(user_display_settings),
            ..
        }) = &self.shown_collection
        else {
            return;
        };
        let key = UserDisplaySettings::key(*id);
        let value = user_display_settings.clone();
        let backend_api = self.backend_api.clone();
        cx.spawn(async move |_, _| {
            persistence::save(&backend_api, &key, &value).await;
        })
        .detach();
    }

    fn set_view(&mut self, view: View, cx: &mut Context<Self>) {
        if self.view != view {
            self.view = view;
            self.show_table(cx);
        }
    }

    fn view_buttons(&self, cx: &mut Context<Self>) -> ButtonGroup {
        let button = |view: View, id: &'static str, icon: IconName, tooltip: String| {
            Button::new(id)
                .icon(icon)
                .tooltip(tooltip)
                .selected(self.view == view)
                .on_click(cx.listener(move |browser, _, _, cx| browser.set_view(view, cx)))
        };
        ButtonGroup::new("spreads-view")
            .ghost()
            .xsmall()
            .child(button(
                View::Compact,
                "spreads-view-compact",
                IconName::Menu,
                t!("SpreadsBrowser.view_compact").to_string(),
            ))
            .child(button(
                View::Full,
                "spreads-view-full",
                IconName::LayoutDashboard,
                t!("SpreadsBrowser.view_full").to_string(),
            ))
    }

    /// The table, or a message in its place.
    fn body(&self, cx: &App) -> AnyElement {
        let theme = cx.theme();
        let spreads = self.shown_collection.as_ref().map(|shown| &shown.spreads);
        let (text, color) = match spreads {
            Some(Spreads::Loaded(table)) if !table.rows.is_empty() => {
                return DataTable::new(&self.table_state)
                    .bordered(false)
                    .small()
                    .into_any_element();
            }
            Some(Spreads::Loaded(_)) => (t!("SpreadsBrowser.no_spreads"), theme.muted_foreground),
            Some(Spreads::Loading) => {
                (t!("SpreadsBrowser.loading_spreads"), theme.muted_foreground)
            }
            Some(Spreads::Failed) => (t!("SpreadsBrowser.spreads_failed"), theme.danger),
            None => (
                t!("SpreadsBrowser.select_collection"),
                theme.muted_foreground,
            ),
        };
        div()
            .p_2()
            .text_sm()
            .text_color(color)
            .child(text.to_string())
            .into_any_element()
    }
}

async fn request_spreads(
    backend_api: &BackendAPI,
    collection_id: CollectionId,
) -> Result<Vec<Spread>, SIError> {
    match collection_id {
        CollectionId::Public(id) => {
            backend_api
                .get_si_public_spreads(&GetPublicSpreads {
                    collection_id: Some(id),
                })
                .await
        }
        CollectionId::Mine(id) => {
            backend_api
                .get_si_spreads(&GetSpreads {
                    collection_id: Some(id),
                })
                .await
        }
        CollectionId::MySpreads => {
            backend_api
                .get_si_spreads(&GetSpreads {
                    collection_id: None,
                })
                .await
        }
    }
}

impl Render for SpreadsBrowser {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = h_flex()
            .w_full()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(self.collection_picker.clone()),
            )
            .child(self.view_buttons(cx).flex_none());
        Frame::new(self.body(cx)).header(header)
    }
}

use std::{collections::BTreeSet, time::Duration};

use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        input::{Input, InputEvent, InputState},
        setting::{SettingGroup, SettingItem, SettingPage},
        table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    BackendAPI,
    limits::{self, Limits},
};

const SAVE_DELAY: Duration = Duration::from_millis(300);
const INPUT_WIDTH: Rems = rems(8.);

pub(super) struct LimitsPage {
    table: Entity<LimitTable>,
}

impl LimitsPage {
    pub(super) fn new(backend_api: BackendAPI, window: &mut Window, cx: &mut App) -> Self {
        Self {
            table: cx.new(|cx| LimitTable::new(backend_api, window, cx)),
        }
    }

    pub(super) fn page(&self) -> SettingPage {
        let table = self.table.clone();
        SettingPage::new(t!("Settings.limits").to_string())
            .group(SettingGroup::new().item(SettingItem::render(move |_, _, _| table.clone())))
    }
}

struct LimitRow {
    spread_id: Uuid,
    name: String,
    input: Entity<InputState>,
    _input_events: Subscription,
}

/// The limits the user set in the cycle form; here they are changed or
/// deleted, never added.
struct LimitTable {
    backend_api: BackendAPI,
    /// `None` while reading.
    limits: Option<Limits>,
    rows: Vec<LimitRow>,
    /// Spreads whose typed limit is not a whole number above zero.
    invalid: BTreeSet<Uuid>,
    /// Waits out `SAVE_DELAY`; a newer change replaces it.
    save: Option<Task<()>>,
    _load: Task<()>,
    _release: Subscription,
}

impl LimitTable {
    fn new(backend_api: BackendAPI, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Closing the dialog drops the table: a save still waiting goes now.
        let release = cx.on_release(|this, cx| {
            if this.save.take().is_some()
                && let Some(limits) = this.limits.take()
            {
                let backend_api = this.backend_api.clone();
                cx.spawn(async move |_| limits::save(&backend_api, &limits).await)
                    .detach();
            }
        });
        let load = {
            let backend_api = backend_api.clone();
            cx.spawn_in(window, async move |this, cx| {
                let limits = limits::load(&backend_api).await;
                // Fails only when the dialog was closed meanwhile.
                let _ = this.update_in(cx, |this, window, cx| this.loaded(limits, window, cx));
            })
        };
        Self {
            backend_api,
            limits: None,
            rows: Vec::new(),
            invalid: BTreeSet::new(),
            save: None,
            _load: load,
            _release: release,
        }
    }

    fn loaded(&mut self, limits: Limits, window: &mut Window, cx: &mut Context<Self>) {
        self.rows = limits
            .by_name()
            .into_iter()
            .map(|(spread_id, spread)| {
                let text = spread.limit.to_string();
                let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
                let input_events = cx.subscribe_in(
                    &input,
                    window,
                    move |this, _, event: &InputEvent, _, cx| {
                        if let InputEvent::Change = event {
                            this.edited(spread_id, cx);
                        }
                    },
                );
                LimitRow {
                    spread_id,
                    name: spread.name.clone(),
                    input,
                    _input_events: input_events,
                }
            })
            .collect();
        self.limits = Some(limits);
        cx.notify();
    }

    fn edited(&mut self, spread_id: Uuid, cx: &mut Context<Self>) {
        let Some(row) = self.rows.iter().find(|row| row.spread_id == spread_id) else {
            return;
        };
        let parsed = limits::parse(&row.input.read(cx).value());
        let name = row.name.clone();
        let Some(limits) = &mut self.limits else {
            return;
        };
        match parsed {
            Some(limit) => {
                self.invalid.remove(&spread_id);
                limits.set(spread_id, &name, limit);
                self.schedule_save(cx);
            }
            None => {
                self.invalid.insert(spread_id);
            }
        }
        cx.notify();
    }

    fn delete(&mut self, spread_id: Uuid, cx: &mut Context<Self>) {
        let Some(limits) = &mut self.limits else {
            return;
        };
        limits.remove(spread_id);
        self.rows.retain(|row| row.spread_id != spread_id);
        self.invalid.remove(&spread_id);
        self.schedule_save(cx);
        cx.notify();
    }

    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        let Some(limits) = self.limits.clone() else {
            return;
        };
        let backend_api = self.backend_api.clone();
        self.save = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            limits::save(&backend_api, &limits).await;
            // Fails only when the dialog was closed meanwhile.
            let _ = this.update(cx, |this, _| this.save = None);
        }));
    }

    fn table_row(&self, row: &LimitRow, cx: &mut Context<Self>) -> TableRow {
        let invalid = self.invalid.contains(&row.spread_id);
        let danger = cx.theme().danger;
        let spread_id = row.spread_id;
        TableRow::new()
            .child(TableCell::new().child(row.name.clone()))
            .child(
                TableCell::new().child(
                    Input::new(&row.input)
                        .small()
                        .w(INPUT_WIDTH)
                        // The focus ring would cover the red while typing.
                        .focus_bordered(!invalid)
                        .when(invalid, |this| this.border_color(danger)),
                ),
            )
            .child(
                TableCell::new().child(
                    Button::new(SharedString::from(format!("limit-delete-{spread_id}")))
                        .ghost()
                        .xsmall()
                        .icon(IconName::Trash)
                        .tooltip(t!("Settings.limit_delete").to_string())
                        .on_click(cx.listener(move |this, _, _, cx| this.delete(spread_id, cx))),
                ),
            )
    }
}

impl Render for LimitTable {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        if self.limits.is_none() {
            return v_flex();
        }
        if self.rows.is_empty() {
            return v_flex()
                .text_sm()
                .text_color(muted)
                .child(t!("Settings.limits_empty").to_string());
        }
        let header = TableHeader::new().child(
            TableRow::new()
                .child(TableHead::new().child(t!("Settings.limit_spread").to_string()))
                .child(TableHead::new().child(t!("Settings.limit_lots").to_string()))
                .child(TableHead::new()),
        );
        let rows: Vec<TableRow> = self
            .rows
            .iter()
            .map(|row| self.table_row(row, cx))
            .collect();
        let danger = cx.theme().danger;
        let errors = self
            .rows
            .iter()
            .filter(|row| self.invalid.contains(&row.spread_id))
            .map(|row| {
                div().text_sm().text_color(danger).child(
                    t!("Settings.limit_invalid", spread = row.name.as_str()).to_string(),
                )
            });
        v_flex()
            .gap_2()
            .child(
                Table::new()
                    .small()
                    .child(header)
                    .child(TableBody::new().children(rows)),
            )
            .children(errors)
    }
}

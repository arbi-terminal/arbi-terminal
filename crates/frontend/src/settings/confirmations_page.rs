use gpui_kit::{
    App, AppContext as _, Context, Entity, Task,
    component::setting::{SettingField, SettingGroup, SettingItem, SettingPage},
};
use rust_i18n::t;

use crate::{
    BackendAPI,
    confirmations::{self, Confirmations},
};

pub(super) struct ConfirmationsPage {
    state: Entity<ConfirmationsState>,
}

impl ConfirmationsPage {
    pub(super) fn new(backend_api: BackendAPI, cx: &mut App) -> Self {
        Self {
            state: cx.new(|cx| ConfirmationsState::new(backend_api, cx)),
        }
    }

    pub(super) fn page(&self, cx: &App) -> SettingPage {
        let (shown, changed) = (self.state.clone(), self.state.clone());
        let opening_order = SettingField::switch(
            move |cx| {
                let confirmations = &shown.read(cx).confirmations;
                confirmations.as_ref().is_some_and(|c| c.opening_order)
            },
            move |on, cx| {
                changed.update(cx, |state, cx| {
                    state.change(|confirmations| confirmations.opening_order = on, cx)
                })
            },
        );
        let reading = self.state.read(cx).confirmations.is_none();
        SettingPage::new(t!("Settings.confirmations").to_string()).group(
            SettingGroup::new().item(
                SettingItem::new(
                    t!("Settings.confirm_opening_order").to_string(),
                    opening_order,
                )
                .disabled(reading),
            ),
        )
    }
}

struct ConfirmationsState {
    backend_api: BackendAPI,
    /// `None` while reading: the switches are disabled.
    confirmations: Option<Confirmations>,
    _load: Task<()>,
}

impl ConfirmationsState {
    fn new(backend_api: BackendAPI, cx: &mut Context<Self>) -> Self {
        let load = {
            let backend_api = backend_api.clone();
            cx.spawn(async move |this, cx| {
                let confirmations = confirmations::load(&backend_api).await;
                // Fails only when the dialog was closed meanwhile.
                let _ = this.update(cx, |this, cx| {
                    this.confirmations = Some(confirmations);
                    cx.notify();
                });
            })
        };
        Self {
            backend_api,
            confirmations: None,
            _load: load,
        }
    }

    /// Saved at once.
    fn change(&mut self, change: impl FnOnce(&mut Confirmations), cx: &mut Context<Self>) {
        let Some(confirmations) = &mut self.confirmations else {
            return;
        };
        change(confirmations);
        let confirmations = confirmations.clone();
        let backend_api = self.backend_api.clone();
        // Detached: closing the dialog must not drop the save.
        cx.spawn(async move |_, _| confirmations::save(&backend_api, &confirmations).await)
            .detach();
        cx.notify();
    }
}

use backend::api::APIKeyType;
use gpui_kit::{
    App, AppContext as _, Axis, Entity, Render, Window,
    component::setting::{SettingField, SettingGroup, SettingItem, SettingPage},
};
use rust_i18n::t;

use super::{
    api_key_input_form::{APIKeyEvent, APIKeyInputForm},
    finam_account_select::FinamAccountSelect,
};
use crate::BackendAPI;

pub(super) struct APISettingsPage {
    finam: Entity<APIKeyInputForm>,
    finam_account: Entity<FinamAccountSelect>,
    si: Entity<APIKeyInputForm>,
}

impl APISettingsPage {
    pub(super) fn new(backend_api: BackendAPI, window: &mut Window, cx: &mut App) -> Self {
        let mut form =
            |key_type| cx.new(|cx| APIKeyInputForm::new(backend_api.clone(), key_type, window, cx));
        let finam = form(APIKeyType::FinamTradeAPI);
        let si = form(APIKeyType::SIAPI);
        let finam_account = cx.new(|cx| FinamAccountSelect::new(backend_api, window, cx));
        window
            .subscribe(&finam, cx, {
                let finam_account = finam_account.clone();
                move |_, event: &APIKeyEvent, window, cx| {
                    finam_account.update(cx, |finam_account, cx| match event {
                        APIKeyEvent::Stored => finam_account.key_stored(window, cx),
                        APIKeyEvent::Missing => finam_account.key_missing(window, cx),
                    })
                }
            })
            .detach();
        Self {
            finam,
            finam_account,
            si,
        }
    }

    pub(super) fn page(&self) -> SettingPage {
        SettingPage::new(t!("Settings.api_settings").to_string())
            .group(
                SettingGroup::new()
                    .title(t!("Settings.finam").to_string())
                    .item(item(t!("Settings.key").to_string(), &self.finam))
                    .item(item(
                        t!("Settings.account").to_string(),
                        &self.finam_account,
                    )),
            )
            .group(
                SettingGroup::new()
                    .title(t!("Settings.si").to_string())
                    .item(item(t!("Settings.key").to_string(), &self.si)),
            )
    }
}

fn item<V: Render>(title: String, view: &Entity<V>) -> SettingItem {
    let view = view.clone();
    SettingItem::new(title, SettingField::render(move |_, _, _| view.clone()))
        .layout(Axis::Vertical)
}

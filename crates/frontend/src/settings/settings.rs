use gpui_kit::{
    App, ParentElement as _, Rems, Styled as _, Window,
    component::{
        Sizable as _, WindowExt, dialog::DialogEntrance, group_box::GroupBoxVariant,
        setting::Settings,
    },
    div, rems,
};
use rust_i18n::t;

use super::{
    api_settings_page::APISettingsPage, appearance::Appearance,
    confirmations_page::ConfirmationsPage, fees_page::FeesPage, limits_page::LimitsPage,
};
use crate::BackendAPI;

const DIALOG_WIDTH: Rems = rems(48.);
const CONTENT_HEIGHT: Rems = rems(28.);

/// kit calls the builder again on every redraw of the dialog layer, so it
/// must stay cheap: entities the dialog needs are created here, before
/// `open_dialog`, not inside it. They live as long as the dialog, so closing
/// it drops the typed key and the last message.
pub(crate) fn open(backend_api: BackendAPI, window: &mut Window, cx: &mut App) {
    let api_settings = APISettingsPage::new(backend_api.clone(), window, cx);
    let fees = FeesPage::new(backend_api.clone(), window, cx);
    let limits = LimitsPage::new(backend_api.clone(), window, cx);
    let confirmations = ConfirmationsPage::new(backend_api.clone(), cx);
    let appearance = Appearance::new(backend_api, window, cx);
    window.open_dialog(cx, move |dialog, window, cx| {
        dialog
            .title(t!("Settings.title").to_string())
            .w(DIALOG_WIDTH.to_pixels(window.rem_size()))
            .centered()
            .entrance(DialogEntrance::Fade)
            // Enter in a key field saves the key; it must not close the dialog too.
            .on_ok(|_, _, _| false)
            .child(
                div().h(CONTENT_HEIGHT).child(
                    Settings::new("settings")
                        .small()
                        .with_group_variant(GroupBoxVariant::Outline)
                        .page(api_settings.page())
                        .page(fees.page())
                        .page(limits.page())
                        .page(confirmations.page(cx))
                        .page(appearance.page()),
                ),
            )
    });
}

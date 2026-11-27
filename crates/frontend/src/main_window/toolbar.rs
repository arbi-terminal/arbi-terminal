use gpui_kit::{
    component::{IconName, button::Button, toolbar::Toolbar as KitToolbar},
    *,
};
use rust_i18n::t;

use super::help_menu::HelpMenu;
use crate::{BackendAPI, settings};

#[derive(IntoElement)]
pub(super) struct Toolbar {
    backend_api: BackendAPI,
}

impl Toolbar {
    pub(super) fn new(backend_api: BackendAPI) -> Self {
        Self { backend_api }
    }
}

impl RenderOnce for Toolbar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let help_menu = HelpMenu::new(self.backend_api.clone());
        let backend_api = self.backend_api;
        KitToolbar::new("main-toolbar")
            .child(
                Button::new("open-settings")
                    .icon(IconName::Settings)
                    .label(t!("Settings.open").to_string())
                    .on_click(move |_, window, cx| settings::open(backend_api.clone(), window, cx)),
            )
            .content(help_menu)
    }
}

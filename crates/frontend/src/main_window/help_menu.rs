use gpui_kit::{
    assets::IconName,
    component::{
        Sizable as _,
        button::{Button, ButtonVariants as _},
        menu::{DropdownMenu as _, PopupMenuItem},
    },
    *,
};
use rust_i18n::t;

use super::report_dialog::ReportDialog;
use crate::BackendAPI;

const KNOWLEDGE_BASE_URL: &str = "https://arbi-terminal.ru/docs/";

#[derive(IntoElement)]
pub(super) struct HelpMenu {
    backend_api: BackendAPI,
}

impl HelpMenu {
    pub(super) fn new(backend_api: BackendAPI) -> Self {
        Self { backend_api }
    }
}

impl RenderOnce for HelpMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let backend_api = self.backend_api;
        // A menu button is not `Sizable`, so the toolbar does not style it.
        Button::new("help")
            .icon(IconName::CircleQuestionMark)
            .ghost()
            .small()
            .accessibility_label(t!("Help.title").to_string())
            .tooltip(t!("Help.title").to_string())
            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                let backend_api = backend_api.clone();
                menu.item(PopupMenuItem::new(t!("Help.report").to_string()).on_click(
                    move |_, window, cx| ReportDialog::open(backend_api.clone(), window, cx),
                ))
                .item(PopupMenuItem::link(
                    t!("Help.knowledge_base").to_string(),
                    KNOWLEDGE_BASE_URL,
                ))
            })
    }
}

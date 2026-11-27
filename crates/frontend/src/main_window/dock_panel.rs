use gpui_kit::{
    component::{
        ActiveTheme,
        dock::{BasePanel, Panel, PanelEvent},
    },
    *,
};

use super::layout::PanelKind;

/// A panel view as the dock holds it, with half the gap between frames around
/// it, so two neighbours make one full gap. The dock fills behind panels with
/// its own colour, so the gap paints the window's.
pub(super) struct DockPanel {
    kind: PanelKind,
    view: AnyView,
    focus_handle: FocusHandle,
}

impl DockPanel {
    pub(super) fn new(kind: PanelKind, view: AnyView, cx: &mut Context<Self>) -> Self {
        Self {
            kind,
            view,
            focus_handle: cx.focus_handle(),
        }
    }
}

impl BasePanel for DockPanel {
    fn panel_name(&self) -> &'static str {
        self.kind.name()
    }

    /// No control offers zoom without a title bar, but a key bound to kit's
    /// `ToggleZoom` still would.
    fn zoomable(&self, _: &App) -> bool {
        false
    }
}

impl Panel for DockPanel {
    /// Each view draws its own frame and header, so it looks the same in any
    /// layout or window. Kit's title bar would be a second header, with a
    /// "⋯" menu for zoom.
    fn title_bar(&self, _: &App) -> bool {
        false
    }
}

impl EventEmitter<PanelEvent> for DockPanel {}

impl Focusable for DockPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for DockPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(cx.theme().spacing_tokens().xxs)
            .bg(cx.theme().title_bar)
            .child(self.view.clone())
    }
}

use std::sync::{Arc, LazyLock};

use gpui_kit::{
    component::{ActiveTheme, TitleBar as KitTitleBar, h_flex, separator::Separator},
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;

use super::toolbar::Toolbar;

/// How much of the bar's top the Windows window frame covers when the window is not maximized:
/// gpui puts the client area's top at the window's top. Matched on a run.
const WINDOWS_FRAME_TOP: Pixels = px(2.);

static APP_ICON: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../../assets/app-icon.svg").to_vec(),
    ))
});

#[derive(IntoElement)]
pub(super) struct TitleBar {
    toolbar: Toolbar,
}

impl TitleBar {
    pub(super) fn new(toolbar: Toolbar) -> Self {
        Self { toolbar }
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let under_windows_frame =
            cfg!(target_os = "windows") && !window.is_maximized() && !window.is_fullscreen();
        KitTitleBar::new()
            .when(under_windows_frame, |this| this.pt(WINDOWS_FRAME_TOP))
            .child(
                h_flex()
                    .gap_2()
                    .child(img(APP_ICON.clone()).size_4().flex_shrink_0())
                    .child(div().text_sm().child(t!("App.title").to_string())),
            )
            .child(
                h_flex()
                    .h_full()
                    .items_center()
                    .gap_2()
                    // A press on the toolbar must not start a window move.
                    .child(div().occlude().child(self.toolbar))
                    .when(has_window_controls(window), |this| {
                        this.child(
                            Separator::vertical()
                                .h_4()
                                .mr_2()
                                .color(cx.theme().title_bar_border),
                        )
                    }),
            )
    }
}

/// Whether kit draws its own window buttons at the right edge (same rule as kit's `WindowControls`).
fn has_window_controls(window: &Window) -> bool {
    if cfg!(target_os = "linux") {
        matches!(window.window_decorations(), Decorations::Client { .. })
    } else {
        cfg!(target_os = "windows")
    }
}

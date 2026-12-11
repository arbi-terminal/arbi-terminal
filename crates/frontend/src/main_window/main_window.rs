use std::time::Duration;

use gpui_kit::{
    component::{
        ActiveTheme, TitleBar as KitTitleBar,
        dock::{DockArea, DockAreaState, DockEvent, DockSkin},
        v_flex,
    },
    *,
};
use rust_i18n::t;
use tracing::warn;

use super::{
    layout::{self, LAYOUT_VERSION},
    title_bar::TitleBar,
    toolbar::Toolbar,
};
use crate::{
    BackendAPI,
    models::{Cycles, LiveSpreads, SelectedSpread},
};

/// Kit asks to debounce `LayoutChanged`. A save still waiting when the window closes is lost.
const SAVE_DELAY: Duration = Duration::from_millis(300);
// Fits 1366×768 at 150 % scale.
const MIN_WINDOW_WIDTH: Rems = rems(55.);
const MIN_WINDOW_HEIGHT: Rems = rems(29.);

pub(crate) struct MainWindow {
    backend_api: BackendAPI,
    dock_area: Entity<DockArea>,
    _save_task: Option<Task<()>>,
    _layout_changed: Subscription,
}

impl MainWindow {
    /// Call after `gpui_kit::init` (without it, no dialogs) and `theme::init`.
    /// The window opens on a later turn; dropping the task before then cancels it.
    pub(crate) fn open(
        backend_api: BackendAPI,
        selected_spread: Entity<SelectedSpread>,
        live_spreads: Entity<LiveSpreads>,
        cycles: Entity<Cycles>,
        saved_layout: Option<DockAreaState>,
        cx: &mut App,
    ) -> Task<Result<(AnyWindowHandle, Entity<Self>)>> {
        layout::register_panels(&backend_api, &selected_spread, &live_spreads, &cycles, cx);
        let rem = cx.theme().font_size;
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(
                None,
                size(px(1100.0), px(750.0)),
                cx,
            )),
            window_min_size: Some(size(
                MIN_WINDOW_WIDTH.to_pixels(rem),
                MIN_WINDOW_HEIGHT.to_pixels(rem),
            )),
            titlebar: Some(TitlebarOptions {
                // kit leaves it empty; the taskbar and Alt+Tab show it.
                title: Some(t!("App.title").to_string().into()),
                ..KitTitleBar::title_bar_options()
            }),
            // kit leaves it unset, and on Linux unset means the window manager's title bar.
            window_decorations: Some(WindowDecorations::Client),
            ..KitTitleBar::window_options()
        };
        gpui_kit::open_window(options, cx, move |window, cx| {
            cx.new(|cx| {
                Self::new(
                    backend_api,
                    &selected_spread,
                    &live_spreads,
                    &cycles,
                    saved_layout,
                    window,
                    cx,
                )
            })
        })
    }

    fn new(
        backend_api: BackendAPI,
        selected_spread: &Entity<SelectedSpread>,
        live_spreads: &Entity<LiveSpreads>,
        cycles: &Entity<Cycles>,
        saved_layout: Option<DockAreaState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (dock_area, skin) = DockSkin::dock_area("main", Some(LAYOUT_VERSION), window, cx);
        // The gap between frames already marks the boundary.
        skin.set_split_divider_line_visible(false, cx);
        let restored = match saved_layout {
            Some(state) => dock_area
                .update(cx, |area, cx| area.load(state, window, cx))
                .inspect_err(|error| warn!(%error, "saved layout not restored, default layout"))
                .is_ok(),
            None => false,
        };
        if !restored {
            let default_layout = layout::default_layout(
                &backend_api,
                selected_spread,
                live_spreads,
                cycles,
                window,
                cx,
            );
            dock_area.update(cx, |area, cx| area.set_center(default_layout, window, cx));
        }
        // Resizing only: panels are not dragged, closed or rearranged.
        dock_area.update(cx, |area, cx| area.set_locked(true, window, cx));
        let layout_changed = cx.subscribe(&dock_area, |main_window, _, event: &DockEvent, cx| {
            if matches!(event, DockEvent::LayoutChanged) {
                main_window.save_later(cx);
            }
        });
        Self {
            backend_api,
            dock_area,
            _save_task: None,
            _layout_changed: layout_changed,
        }
    }

    /// Replacing the task cancels a save still waiting.
    fn save_later(&mut self, cx: &mut Context<Self>) {
        let backend_api = self.backend_api.clone();
        self._save_task = Some(cx.spawn(async move |main_window, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            // Fails only when the window is gone: its layout went with it.
            let Ok(state) = main_window.update(cx, |main_window, cx| {
                main_window.dock_area.read(cx).dump(cx)
            }) else {
                return;
            };
            layout::save_layout(&backend_api, &state).await;
        }));
    }
}

impl Render for MainWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .bg(cx.theme().title_bar)
            .text_color(cx.theme().foreground)
            .child(TitleBar::new(Toolbar::new(self.backend_api.clone())))
            // The other half of the outer gap; see `DockPanel`.
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .p(cx.theme().spacing_tokens().xxs)
                    .child(self.dock_area.clone()),
            )
    }
}

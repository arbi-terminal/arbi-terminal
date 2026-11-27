//! GPUI application startup.

use std::sync::Arc;

use gpui_kit::*;

use backend::api::API;
use futures::executor::block_on;

use crate::{
    BackendAPI, i18n,
    main_window::{self, MainWindow},
    models::{Cycles, LiveSpreads, SelectedSpread},
    theme,
};

pub struct Frontend {
    backend_api: BackendAPI,
}

impl Frontend {
    // Arc<dyn API> spelled out instead of `BackendAPI`: callers outside the crate cannot see the alias.
    pub fn new(backend_api: Arc<dyn API>) -> Self {
        Self { backend_api }
    }

    /// Runs the main window on the calling thread until it closes.
    pub fn run(self) {
        let Self { backend_api } = self;
        i18n::init();
        // What the first frame needs is loaded before the UI starts; no window exists to freeze.
        let saved_layout = block_on(main_window::load_layout(&backend_api));
        let saved_theme = block_on(theme::load_saved(&backend_api));

        gpui_kit::application()
            .with_assets(gpui_kit::assets::AllAssets)
            .run(move |cx| {
                gpui_kit::init(cx);
                // kit follows the OS language; ours is fixed and left to right.
                base::LayoutDirection::Ltr.set_global(cx);
                // Before the window opens, so its first frame is already themed.
                theme::init(saved_theme.as_deref(), cx);
                quit_when_last_window_closes(cx);
                // Models are made here, not by a window, so other windows can be given the
                // same ones. A model lives while something holds its handle.
                let selected_spread = cx.new(|_| SelectedSpread::new(backend_api.clone()));
                let live_spreads = cx.new(|cx| LiveSpreads::new(backend_api.clone(), cx));
                let cycles = cx.new(|cx| Cycles::new(backend_api.clone(), cx));
                MainWindow::open(
                    backend_api,
                    selected_spread,
                    live_spreads,
                    cycles,
                    saved_layout,
                    cx,
                )
                .expect("Failed to open the main window");
                cx.activate(true);
            });
    }
}

fn quit_when_last_window_closes(cx: &mut App) {
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
}

use std::sync::Arc;

use gpui_kit::{
    component::dock::{BasePanelView, DockAreaState, DockLayout, panel_handle, register_panel},
    *,
};
use tracing::debug;

use super::dock_panel::DockPanel;
use crate::{
    BackendAPI,
    cycles_panel::CyclesPanel,
    models::{Cycles, LiveSpreads, SelectedSpread},
    persistence,
    spread_chart::SpreadChart,
    spreads_browser::SpreadsBrowser,
    synthetic_dom::SyntheticDom,
};

const SPREADS_INITIAL_WIDTH: Rems = rems(16.);
const DOM_INITIAL_WIDTH: Rems = rems(19.25);
const CYCLES_INITIAL_HEIGHT: Rems = rems(10.);

/// Bumped when a saved layout can no longer be restored. `DockArea::load`
/// does not check it, so `load_layout` does.
pub(super) const LAYOUT_VERSION: usize = 1;
const LAYOUT_KEY: &str = "main_window.layout";

#[derive(Clone, Copy)]
pub(super) enum PanelKind {
    Spreads,
    Chart,
    Dom,
    Cycles,
}

impl PanelKind {
    const ALL: [Self; 4] = [Self::Spreads, Self::Chart, Self::Dom, Self::Cycles];

    /// Written into the saved layout: never change one.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Spreads => "spreads",
            Self::Chart => "chart",
            Self::Dom => "dom",
            Self::Cycles => "cycles",
        }
    }
}

/// Spreads | chart | DOM above cycles; cycles span the whole width.
pub(super) fn default_layout(
    backend_api: &BackendAPI,
    selected_spread: &Entity<SelectedSpread>,
    live_spreads: &Entity<LiveSpreads>,
    cycles: &Entity<Cycles>,
    window: &mut Window,
    cx: &mut App,
) -> DockLayout {
    let rem = window.rem_size();
    let tabs = |kind: PanelKind, window: &mut Window, cx: &mut App| {
        let panel = new_panel(
            kind,
            backend_api,
            selected_spread,
            live_spreads,
            cycles,
            window,
            cx,
        );
        DockLayout::tabs().panel_view(panel, cx)
    };
    let spreads = tabs(PanelKind::Spreads, window, cx);
    let chart = tabs(PanelKind::Chart, window, cx);
    let dom = tabs(PanelKind::Dom, window, cx);
    let cycles_tabs = tabs(PanelKind::Cycles, window, cx);
    DockLayout::v_split()
        .child(
            DockLayout::h_split()
                .child(spreads, Some(SPREADS_INITIAL_WIDTH.to_pixels(rem)))
                .child(chart, None)
                .child(dom, Some(DOM_INITIAL_WIDTH.to_pixels(rem))),
            None,
        )
        .child(cycles_tabs, Some(CYCLES_INITIAL_HEIGHT.to_pixels(rem)))
}

/// `DockArea::load` rebuilds panels by name through these; call before it.
pub(super) fn register_panels(
    backend_api: &BackendAPI,
    selected_spread: &Entity<SelectedSpread>,
    live_spreads: &Entity<LiveSpreads>,
    cycles: &Entity<Cycles>,
    cx: &mut App,
) {
    for kind in PanelKind::ALL {
        let backend_api = backend_api.clone();
        let selected_spread = selected_spread.clone();
        let live_spreads = live_spreads.clone();
        let cycles = cycles.clone();
        register_panel(cx, kind.name(), move |_, window, cx| {
            new_panel(
                kind,
                &backend_api,
                &selected_spread,
                &live_spreads,
                &cycles,
                window,
                cx,
            )
        });
    }
}

pub(crate) async fn load_layout(backend_api: &BackendAPI) -> Option<DockAreaState> {
    let state: DockAreaState = persistence::load(backend_api, LAYOUT_KEY).await?;
    if state.version != Some(LAYOUT_VERSION) {
        debug!(
            version = ?state.version,
            expected = LAYOUT_VERSION,
            "saved layout is outdated, default layout"
        );
        return None;
    }
    Some(state)
}

pub(super) async fn save_layout(backend_api: &BackendAPI, state: &DockAreaState) {
    persistence::save(backend_api, LAYOUT_KEY, state).await;
}

/// One constructor for the default layout and for `load`, so both build the same panel.
fn new_panel(
    kind: PanelKind,
    backend_api: &BackendAPI,
    selected_spread: &Entity<SelectedSpread>,
    live_spreads: &Entity<LiveSpreads>,
    cycles: &Entity<Cycles>,
    window: &mut Window,
    cx: &mut App,
) -> Arc<dyn BasePanelView> {
    let view = new_view(
        kind,
        backend_api,
        selected_spread,
        live_spreads,
        cycles,
        window,
        cx,
    );
    panel_handle(cx.new(|cx| DockPanel::new(kind, view, cx)))
}

/// The panel's own view, unaware of the layout that places it.
fn new_view(
    kind: PanelKind,
    backend_api: &BackendAPI,
    selected_spread: &Entity<SelectedSpread>,
    live_spreads: &Entity<LiveSpreads>,
    cycles: &Entity<Cycles>,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    match kind {
        PanelKind::Spreads => cx
            .new(|cx| {
                SpreadsBrowser::new(
                    backend_api.clone(),
                    selected_spread.clone(),
                    live_spreads.clone(),
                    window,
                    cx,
                )
            })
            .into(),
        PanelKind::Chart => cx
            .new(|cx| {
                SpreadChart::new(
                    backend_api.clone(),
                    selected_spread.clone(),
                    live_spreads.clone(),
                    cycles.clone(),
                    cx,
                )
            })
            .into(),
        PanelKind::Dom => cx
            .new(|cx| {
                SyntheticDom::new(
                    backend_api.clone(),
                    selected_spread.clone(),
                    cycles.clone(),
                    window,
                    cx,
                )
            })
            .into(),
        PanelKind::Cycles => cx
            .new(|cx| {
                CyclesPanel::new(
                    backend_api.clone(),
                    cycles.clone(),
                    selected_spread.clone(),
                    window,
                    cx,
                )
            })
            .into(),
    }
}

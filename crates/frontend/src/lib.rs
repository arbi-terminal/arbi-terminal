// The whole module tree and its visibility are declared here, inline
// (`mod feature { mod part; }` → `src/feature/part.rs`). A feature keeps its
// submodules private and opens one entry with `pub(crate) use`.

// Only `Frontend` should be reachable outside, so it is truly `pub`; everything else should be `pub(crate)` or `pub(super)`.
#![warn(unreachable_pub)]
// A feature's folder, module and main file share one name (`main_window/main_window.rs`);
// the doubled path is seen only here, callers use the re-export.
#![allow(clippy::module_inception)]

use std::sync::Arc;

use backend::api::API;

mod components {
    mod frame;
    pub(crate) use self::frame::Frame;
}
mod confirmations;
mod cycles_panel {
    mod cycles_panel;
    mod figures;
    mod labels;
    mod listing;
    mod orders_table;
    mod pnl;
    mod titles;
    mod trades_dialog;
    pub(crate) use self::cycles_panel::CyclesPanel;
}
mod execution {
    mod execution;
    mod formula;
    mod lot;
    pub(crate) use self::execution::open;
}
mod fees;
mod finam_account;
pub mod frontend;
mod i18n;
mod limits;
mod main_window {
    mod dock_panel;
    mod help_menu;
    mod layout;
    mod main_window;
    mod report_dialog;
    mod title_bar;
    mod toolbar;
    pub(crate) use self::{layout::load_layout, main_window::MainWindow};
}
mod models {
    mod cycles;
    mod live_spreads;
    mod selected_spread;
    pub(crate) use self::{
        cycles::{
            CycleList, Cycles, CyclesEvent, cycle_created, cycle_label, order_side, selected_cycle,
        },
        live_spreads::{LiveSpreads, Watcher},
        selected_spread::{SelectedSpread, Selection},
    };
}
mod order_form {
    mod command;
    mod confirm_dialog;
    mod confirmation;
    mod create_form;
    mod delete_dialog;
    mod draft;
    mod fields;
    mod limit_picker;
    mod live_order;
    mod order_badge;
    mod order_form;
    mod target;
    pub(crate) use self::{
        create_form::open_new_cycle,
        delete_dialog::{confirm_delete_cycle, confirm_delete_order},
        live_order::{LiveOrder, live_orders},
        order_badge::{BADGE_WIDTH, OrderActions, order_badge, side_color},
        order_form::{kind_menu, open_edit, open_order, order_name, unavailable_text},
        target::{EditableOrder, Target, editable, group_target, target},
    };
}
mod persistence;
mod settings {
    mod api_key_input_form;
    mod api_settings_page;
    mod appearance;
    mod confirmations_page;
    mod fees_page;
    mod finam_account_select;
    mod limits_page;
    mod settings;
    pub(crate) use self::settings::open;
}
mod spread_chart {
    mod crosshair;
    mod history;
    mod history_query;
    mod navigation;
    mod order_levels;
    mod orders;
    mod plot;
    mod scales;
    mod series;
    mod spread_chart;
    mod tags;
    mod ticks;
    mod timeframe;
    mod viewport;
    pub(crate) use self::spread_chart::SpreadChart;
}
mod spreads_browser {
    mod collection;
    mod collection_picker;
    mod collections_delegate;
    mod display_settings;
    mod sort;
    mod spread_status;
    mod spread_table;
    mod spreads_browser;
    mod spreads_delegate;
    mod user_display_settings;
    mod value_format;
    pub(crate) use self::spreads_browser::SpreadsBrowser;
}
mod synthetic_dom {
    mod book;
    mod compression;
    mod formula;
    mod ladder;
    mod orders;
    mod ruler;
    mod status;
    mod synthetic_dom;
    pub(crate) use self::synthetic_dom::SyntheticDom;
}
mod theme;

pub(crate) use i18n::{_rust_i18n_t, _rust_i18n_try_translate};

/// The application API as the frontend holds it: shared by every model.
pub(crate) type BackendAPI = Arc<dyn API>;

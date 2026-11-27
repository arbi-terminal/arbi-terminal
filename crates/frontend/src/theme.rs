//! Themes, fonts and tabular figures. The theme files listed in `THEME_FILES`
//! (`assets/themes/`) are embedded in the binary and registered in gpui-kit's
//! `ThemeRegistry`. The embedded fonts are set once and kept by every theme,
//! so text looks and measures the same on every machine.
//!
//! Every theme must have a name no other theme has, as themes are looked up
//! by name. It must set `"shadow": true` and `highlight` and must not set
//! `radius`, `radius.lg`, font sizes or font families. `apply_config` writes
//! such a setting only when the file has it, so otherwise a theme would keep
//! the value left by the theme picked before it, or replace our fonts. kit's
//! own Default Light / Dark set no shadow; they keep `true` because no theme
//! turns it off.

use std::{borrow::Cow, sync::Arc};

use gpui_kit::{
    App, Context, Div, Empty, FontFeatures, IntoElement, Render, SharedString, Stateful, Styled,
    Window,
    base::{Root, RootPlugin},
    component::{Theme, ThemeRegistry},
};

use crate::{BackendAPI, persistence};

/// Pairs a theme file's name (for log messages) with its embedded content.
macro_rules! theme_file {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../assets/themes/", $name, ".json")),
        )
    };
}

const THEME_FILES: [(&str, &str); 16] = [
    theme_file!("alduin"),
    theme_file!("asciinema"),
    theme_file!("aurora"),
    theme_file!("ayu"),
    theme_file!("catppuccin"),
    theme_file!("everforest"),
    theme_file!("flexoki"),
    theme_file!("gruvbox"),
    theme_file!("hybrid"),
    theme_file!("jellybeans"),
    theme_file!("molokai"),
    theme_file!("night-owl"),
    theme_file!("solarized"),
    theme_file!("spaceduck"),
    theme_file!("tokyonight"),
    theme_file!("twilight"),
];

/// Inter and JetBrains Mono, SIL OFL 1.1; licences next to the files.
const FONTS: [&[u8]; 4] = [
    include_bytes!("../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
];
const UI_FONT: &str = "Inter";
const MONO_FONT: &str = "JetBrains Mono";

/// Ours, from `night-owl.json`.
const STARTUP_THEME: &str = "Night Owl";
/// The chosen theme's name.
const THEME_KEY: &str = "theme";

/// Registers the fonts, tabular figures and the theme files and applies the
/// saved theme, or the startup one if none is saved or it is no longer
/// registered. Call once at startup, after `gpui_kit::init` and before any
/// window opens: a window's root takes only the plugins registered by then.
pub(crate) fn init(saved: Option<&str>, cx: &mut App) {
    load_fonts(cx);
    Root::register_plugin::<TabularFigures>(cx, |_, _| TabularFigures);
    register_themes(cx);
    let themes = ThemeRegistry::global(cx).themes();
    let name = saved
        .filter(|name| themes.contains_key(*name))
        .unwrap_or(STARTUP_THEME);
    apply(name, cx);
}

pub(crate) async fn load_saved(backend_api: &BackendAPI) -> Option<String> {
    persistence::load(backend_api, THEME_KEY).await
}

/// Kept for the next run; a failed save is only logged.
pub(crate) fn save(backend_api: &BackendAPI, name: &str, cx: &App) {
    let backend_api = backend_api.clone();
    let name = name.to_owned();
    cx.spawn(async move |_| persistence::save(&backend_api, THEME_KEY, &name).await)
        .detach();
}

/// Registers the embedded fonts and makes them the theme's fonts; if they do
/// not load, the platform fonts stay.
fn load_fonts(cx: &mut App) {
    if let Err(error) = cx.text_system().add_fonts(FONTS.map(Cow::Borrowed).into()) {
        tracing::warn!("cannot load the embedded fonts, using the system ones: {error}");
        return;
    }
    // Set once: no theme file names a font, so every theme keeps them.
    Theme::update(cx, |theme| {
        theme.font_family = UI_FONT.into();
        theme.mono_font_family = MONO_FONT.into();
    });
}

/// Equal-width digits (OpenType `tnum`), so numbers line up in columns. Set on
/// every window's root, so kit's dialogs, menus and tooltips get it too.
struct TabularFigures;

impl Render for TabularFigures {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl RootPlugin for TabularFigures {
    fn style(&self, surface: &mut Stateful<Div>, _: &mut Window, _: &mut App) {
        surface.text_style().font_features =
            Some(FontFeatures(Arc::new(vec![("tnum".into(), 1)])));
    }
}

/// Adds every embedded theme file to gpui-kit's registry.
fn register_themes(cx: &mut App) {
    let registry = ThemeRegistry::global_mut(cx);
    for (file, content) in THEME_FILES {
        // A bad file costs its themes, not the app.
        if let Err(error) = registry.load_themes_from_str(content) {
            tracing::error!("cannot read theme file {file}.json: {error}");
        }
    }
}

/// Switches every window to the registered theme called `name`; an unknown
/// name is ignored.
///
/// The only way the theme changes. kit keeps the chosen theme only for its
/// own mode; `Theme::change` or `Theme::sync_system_appearance` would switch
/// to the other mode and bring back kit's Default theme for it.
pub(crate) fn apply(name: &str, cx: &mut App) {
    let Some(config) = ThemeRegistry::global(cx).themes().get(name).cloned() else {
        tracing::warn!("unknown theme {name:?}, keeping the current one");
        return;
    };
    Theme::update(cx, |theme| theme.apply_config(&config));
}

/// Names of all registered themes, kit's Default ones included, in kit's order.
pub(crate) fn names(cx: &App) -> Vec<SharedString> {
    ThemeRegistry::global(cx)
        .sorted_themes()
        .into_iter()
        .map(|config| config.name.clone())
        .collect()
}

pub(crate) fn current(cx: &App) -> SharedString {
    Theme::global(cx).theme_name().clone()
}

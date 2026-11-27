use gpui_kit::{
    App, AppContext as _, Entity, Rems, SharedString, Styled as _, Window,
    component::{
        searchable_list::{SearchableListDelegate as _, SearchableVec},
        select::{Select, SelectEvent, SelectState},
        setting::{SettingField, SettingGroup, SettingItem, SettingPage},
    },
    rems,
};
use rust_i18n::t;

use crate::{BackendAPI, theme};

type ThemeList = SearchableVec<SharedString>;

const THEME_SELECT_WIDTH: Rems = rems(16.);

pub(super) struct Appearance {
    theme: Entity<SelectState<ThemeList>>,
}

impl Appearance {
    pub(super) fn new(backend_api: BackendAPI, window: &mut Window, cx: &mut App) -> Self {
        let themes = SearchableVec::new(theme::names(cx));
        let selected = themes.position(&theme::current(cx));
        let select = cx.new(|cx| SelectState::new(themes, selected, window, cx).searchable(true));
        cx.subscribe(&select, move |_, event: &SelectEvent<ThemeList>, cx| {
            if let SelectEvent::Confirm(Some(name)) = event {
                theme::apply(name, cx);
                theme::save(&backend_api, name, cx);
            }
        })
        .detach();
        Self { theme: select }
    }

    pub(super) fn page(&self) -> SettingPage {
        let select = self.theme.clone();
        SettingPage::new(t!("Settings.appearance").to_string()).group(SettingGroup::new().item(
            SettingItem::new(
                t!("Settings.theme").to_string(),
                SettingField::render(move |_, _, _| Select::new(&select).w(THEME_SELECT_WIDTH)),
            ),
        ))
    }
}

use std::time::Duration;

use backend::api::service::{errors::Error as ServiceError, results::Account};
use gpui_kit::{
    component::{
        ActiveTheme as _, h_flex,
        select::{Select, SelectEvent, SelectItem, SelectState},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_decimal::{Decimal, RoundingStrategy};
use rust_i18n::t;

use crate::{BackendAPI, finam_account};

/// `get_accounts` answers «not authenticated» while the Finam session is
/// still starting, right after the key is saved.
const RETRIES: usize = 3;
const RETRY_DELAY: Duration = Duration::from_secs(1);

type AccountList = Vec<FinamAccount>;

#[derive(Clone)]
struct FinamAccount {
    account_id: SharedString,
    kind: SharedString,
    equity: Option<Decimal>,
}

impl From<Account> for FinamAccount {
    fn from(account: Account) -> Self {
        Self {
            account_id: account.account_id.into(),
            kind: account.r#type.into(),
            equity: account.equity,
        }
    }
}

impl SelectItem for FinamAccount {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        let id = self.account_id.as_str();
        let kind = self.kind.as_str();
        match self.equity {
            Some(equity) => t!(
                "Settings.finam_account",
                id = id,
                kind = kind,
                equity = format!(
                    "{:.2}",
                    equity.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
                )
            ),
            None => t!("Settings.finam_account_no_equity", id = id, kind = kind),
        }
        .to_string()
        .into()
    }

    fn value(&self) -> &SharedString {
        &self.account_id
    }
}

enum AccountsState {
    KeyUnknown,
    KeyMissing,
    Loading,
    Loaded,
    Failed(Failure),
}

enum Failure {
    NotAuthenticated,
    Unavailable,
}

/// The Finam account new cycles are created on, chosen from the key's
/// accounts. Its owner tells it whether the Finam key is stored.
pub(super) struct FinamAccountSelect {
    backend_api: BackendAPI,
    select: Entity<SelectState<AccountList>>,
    accounts_state: AccountsState,
    _select_events: Subscription,
    _task: Option<Task<()>>,
}

impl FinamAccountSelect {
    pub(super) fn new(
        backend_api: BackendAPI,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let select = cx.new(|cx| SelectState::new(AccountList::new(), None, window, cx));
        let select_events =
            cx.subscribe(&select, |this, _, event: &SelectEvent<AccountList>, cx| {
                if let SelectEvent::Confirm(Some(account_id)) = event {
                    finam_account::save(&this.backend_api, account_id, cx);
                }
            });
        Self {
            backend_api,
            select,
            accounts_state: AccountsState::KeyUnknown,
            _select_events: select_events,
            _task: None,
        }
    }

    pub(super) fn key_stored(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.accounts_state = AccountsState::Loading;
        cx.notify();
        let backend_api = self.backend_api.clone();
        self._task = Some(cx.spawn_in(window, async move |this, cx| {
            let mut retries = RETRIES;
            let accounts = loop {
                match backend_api.get_accounts().await {
                    Err(ServiceError::TradeAPINotAuthenticated) if retries > 0 => {
                        retries -= 1;
                        cx.background_executor().timer(RETRY_DELAY).await;
                    }
                    answer => break answer,
                }
            };
            let saved = finam_account::load_saved(&backend_api).await;
            // Closing the dialog drops the select and this task with it, so in
            // practice `update_in` does not fail.
            let _ = this.update_in(cx, |this, window, cx| {
                this.accounts_loaded(accounts, saved, window, cx)
            });
        }));
    }

    /// The account belonged to the key, so it goes with it.
    pub(super) fn key_missing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self._task = None;
        self.accounts_state = AccountsState::KeyMissing;
        self.select.update(cx, |select, cx| {
            select.set_items(AccountList::new(), window, cx)
        });
        finam_account::clear(&self.backend_api, cx);
        cx.notify();
    }

    fn accounts_loaded(
        &mut self,
        accounts: Result<Vec<Account>, ServiceError>,
        saved: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.accounts_state = match accounts {
            Ok(accounts) => {
                let list: AccountList = accounts.into_iter().map(FinamAccount::from).collect();
                self.select.update(cx, |select, cx| {
                    select.set_items(list, window, cx);
                    // A saved account the key no longer has stays unselected.
                    if let Some(account_id) = saved {
                        select.set_selected_value(&account_id.into(), window, cx);
                    }
                });
                AccountsState::Loaded
            }
            Err(ServiceError::TradeAPINotAuthenticated) => {
                AccountsState::Failed(Failure::NotAuthenticated)
            }
            Err(_) => AccountsState::Failed(Failure::Unavailable),
        };
        cx.notify();
    }

    fn placeholder(&self) -> String {
        match self.accounts_state {
            AccountsState::KeyMissing => t!("Settings.accounts_need_key").to_string(),
            AccountsState::Loading => t!("Settings.accounts_loading").to_string(),
            AccountsState::Loaded => t!("Settings.choose_account").to_string(),
            AccountsState::KeyUnknown | AccountsState::Failed(_) => String::new(),
        }
    }

    fn failure_text(&self) -> Option<String> {
        let text = match self.accounts_state {
            AccountsState::Failed(Failure::NotAuthenticated) => {
                t!("Settings.accounts_not_authenticated")
            }
            AccountsState::Failed(Failure::Unavailable) => t!("Settings.accounts_failed"),
            AccountsState::KeyUnknown
            | AccountsState::KeyMissing
            | AccountsState::Loading
            | AccountsState::Loaded => return None,
        };
        Some(text.to_string())
    }
}

impl Render for FinamAccountSelect {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_2()
            .child(
                Select::new(&self.select)
                    .placeholder(self.placeholder())
                    .empty(|_, cx| {
                        h_flex()
                            .justify_center()
                            .py_6()
                            .text_color(cx.theme().muted_foreground)
                            .child(t!("Settings.no_accounts").to_string())
                    })
                    .disabled(!matches!(self.accounts_state, AccountsState::Loaded)),
            )
            .when_some(self.failure_text(), |this, text| {
                this.child(div().text_sm().text_color(cx.theme().danger).child(text))
            })
    }
}

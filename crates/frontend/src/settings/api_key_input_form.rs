use backend::api::{
    APIKeyType,
    service::{
        commands::{DeleteAPIKey, SaveAPIKey},
        errors::Error as ServiceError,
        queries::APIKeyExists,
    },
};
use gpui_kit::{
    component::{
        ActiveTheme as _, Disableable as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Input, InputEvent, InputState},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;

use crate::BackendAPI;

const STORED_KEY_PLACEHOLDER: &str = "••••••••••••";

/// What the key store said last.
#[derive(Clone, Copy, PartialEq)]
enum KeyState {
    Unknown,
    Stored,
    Missing,
}

/// What the key store said last, for views that depend on the key.
pub(super) enum APIKeyEvent {
    Stored,
    Missing,
}

#[derive(Clone, Copy, PartialEq)]
enum Operation {
    Check,
    Save,
    Delete,
}

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Idle,
    Busy,
    Failed(Operation),
}

/// One key's form. Lives with the dialog: closing it drops the typed key and
/// the last result; the next open checks the key store again.
pub(super) struct APIKeyInputForm {
    backend_api: BackendAPI,
    key_type: APIKeyType,
    input: Entity<InputState>,
    key_state: KeyState,
    status: Status,
    _input_events: Subscription,
    _task: Option<Task<()>>,
}

impl APIKeyInputForm {
    pub(super) fn new(
        backend_api: BackendAPI,
        key_type: APIKeyType,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).masked(true));
        let input_events = cx.subscribe_in(
            &input,
            window,
            |form, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => form.input_changed(cx),
                InputEvent::PressEnter { .. } => form.save(window, cx),
                InputEvent::Focus | InputEvent::Blur => {}
            },
        );
        let mut form = Self {
            backend_api,
            key_type,
            input,
            key_state: KeyState::Unknown,
            status: Status::Idle,
            _input_events: input_events,
            _task: None,
        };
        form.check(window, cx);
        form
    }

    fn check(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let query = APIKeyExists {
            key_type: self.key_type,
        };
        self.ask_backend(
            Operation::Check,
            async move |backend_api| {
                let exists = backend_api.api_key_exists(&query).await?;
                Ok(if exists {
                    KeyState::Stored
                } else {
                    KeyState::Missing
                })
            },
            window,
            cx,
        );
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Enter reaches here even while the button is disabled.
        if !self.can_save(cx) {
            return;
        }
        let command = SaveAPIKey {
            key_type: self.key_type,
            api_key: self.input.read(cx).value().trim().to_owned(),
        };
        self.ask_backend(
            Operation::Save,
            async move |backend_api| {
                backend_api.save_api_key(&command).await?;
                Ok(KeyState::Stored)
            },
            window,
            cx,
        );
    }

    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_delete() {
            return;
        }
        let command = DeleteAPIKey {
            key_type: self.key_type,
        };
        self.ask_backend(
            Operation::Delete,
            async move |backend_api| {
                backend_api.delete_api_key(&command).await?;
                Ok(KeyState::Missing)
            },
            window,
            cx,
        );
    }

    fn input_changed(&mut self, cx: &mut Context<Self>) {
        if let Status::Failed(_) = self.status {
            self.status = Status::Idle;
        }
        // Even without a failure: whether Save is enabled depends on the typed text.
        cx.notify();
    }

    fn ask_backend(
        &mut self,
        operation: Operation,
        call: impl AsyncFnOnce(BackendAPI) -> Result<KeyState, ServiceError> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.status = Status::Busy;
        cx.notify();
        let backend_api = self.backend_api.clone();
        self._task = Some(cx.spawn_in(window, async move |form, cx| {
            let answer = call(backend_api).await;
            // Closing the dialog drops the form and this task with it, so in practice
            // `update_in` does not fail. A call already started still finishes:
            // `UIController` runs it with `runtime.spawn`.
            let _ = form.update_in(cx, |form, window, cx| {
                form.backend_answered(operation, answer, window, cx)
            });
        }));
    }

    fn backend_answered(
        &mut self,
        operation: Operation,
        answer: Result<KeyState, ServiceError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(key_state) => {
                self.key_state = key_state;
                self.status = Status::Idle;
                match key_state {
                    KeyState::Stored => cx.emit(APIKeyEvent::Stored),
                    KeyState::Missing => cx.emit(APIKeyEvent::Missing),
                    KeyState::Unknown => {}
                }
            }
            Err(_) => self.status = Status::Failed(operation),
        }
        self.input.update(cx, |input, cx| match self.key_state {
            KeyState::Stored => {
                // `set_value` also drops the edit history, so undo cannot bring the key back.
                input.set_value("", window, cx);
                input.set_placeholder(STORED_KEY_PLACEHOLDER, window, cx);
            }
            KeyState::Missing | KeyState::Unknown => {
                input.set_placeholder(t!("Settings.key_placeholder").to_string(), window, cx);
            }
        });
        cx.notify();
    }

    fn is_busy(&self) -> bool {
        self.status == Status::Busy
    }

    fn can_edit(&self) -> bool {
        !self.is_busy() && self.key_state != KeyState::Stored
    }

    fn can_save(&self, cx: &App) -> bool {
        self.can_edit() && self.has_input(cx)
    }

    fn can_delete(&self) -> bool {
        !self.is_busy() && self.key_state == KeyState::Stored
    }

    fn has_input(&self, cx: &App) -> bool {
        self.input
            .read(cx)
            .text()
            .chars()
            .any(|c| !c.is_whitespace())
    }

    fn message(&self, cx: &App) -> Option<(SharedString, Hsla)> {
        let theme = cx.theme();
        let (text, color) = match (self.status, self.key_state) {
            (Status::Busy, _) => return None,
            (Status::Failed(Operation::Check), _) | (Status::Idle, KeyState::Unknown) => {
                (t!("Settings.check_failed"), theme.danger)
            }
            (Status::Failed(Operation::Save), _) => (t!("Settings.save_failed"), theme.danger),
            (Status::Failed(Operation::Delete), _) => (t!("Settings.delete_failed"), theme.danger),
            (Status::Idle, KeyState::Stored) => (t!("Settings.key_stored"), theme.success),
            (Status::Idle, KeyState::Missing) => {
                (t!("Settings.key_missing"), theme.muted_foreground)
            }
        };
        Some((text.to_string().into(), color))
    }
}

impl EventEmitter<APIKeyEvent> for APIKeyInputForm {}

impl Render for APIKeyInputForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_3()
            .child(Input::new(&self.input).disabled(!self.can_edit()))
            .child(
                h_flex()
                    .gap_3()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .when_some(self.message(cx), |this, (message, color)| {
                                this.text_color(color).child(message)
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("delete-key")
                                    .danger()
                                    .outline()
                                    .label(t!("Settings.delete").to_string())
                                    .disabled(!self.can_delete())
                                    .on_click(
                                        cx.listener(|form, _, window, cx| form.delete(window, cx)),
                                    ),
                            )
                            .child(
                                Button::new("save-key")
                                    .primary()
                                    .label(t!("Settings.save").to_string())
                                    .disabled(!self.can_save(cx))
                                    .on_click(
                                        cx.listener(|form, _, window, cx| form.save(window, cx)),
                                    ),
                            ),
                    ),
            )
    }
}

use std::rc::Rc;

use gpui_kit::{
    component::{
        ActiveTheme as _, Disableable as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Input, InputState},
        popover::Popover,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;

use super::fields::error_text;

const WIDTH: Rems = rems(14.);

pub(super) enum LimitEvent {
    OpenChanged(bool),
    Save,
}

type OnEvent = Rc<dyn Fn(&LimitEvent, &mut Window, &mut App)>;

/// «Limit: N», «Set up»: the link opens a field for the spread's limit. Enter
/// in the field reaches the form through its `InputState`.
#[derive(IntoElement)]
pub(super) struct LimitPicker {
    pub(super) limit: u32,
    pub(super) is_open: bool,
    /// The typed limit is not a whole number above zero.
    pub(super) invalid: bool,
    pub(super) disabled: bool,
    pub(super) input: Entity<InputState>,
    pub(super) on_event: OnEvent,
}

impl RenderOnce for LimitPicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let on_open = self.on_event.clone();
        let on_save = self.on_event.clone();
        let content = v_flex()
            .gap_2()
            .child(Input::new(&self.input).small())
            .when(self.invalid, |this| {
                this.child(error_text(t!("OrderForm.limit_invalid").to_string(), cx))
            })
            .child(
                Button::new("order-form-limit-save")
                    .primary()
                    .small()
                    .label(t!("OrderForm.limit_save").to_string())
                    .on_click(move |_, window, cx| on_save(&LimitEvent::Save, window, cx)),
            );
        h_flex()
            .gap_2()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child(t!("OrderForm.limit", limit = self.limit).to_string())
            .child(
                Popover::new("order-form-limit")
                    .anchor(Anchor::TopLeft)
                    .open(self.is_open)
                    .on_open_change(move |open, window, cx| {
                        on_open(&LimitEvent::OpenChanged(*open), window, cx)
                    })
                    .track_focus(&self.input.focus_handle(cx))
                    .trigger(
                        Button::new("order-form-limit-set-up")
                            .link()
                            .xsmall()
                            .label(t!("OrderForm.limit_set_up").to_string())
                            .disabled(self.disabled),
                    )
                    .w(WIDTH)
                    .child(content),
            )
    }
}

use std::rc::Rc;

use gpui_kit::{
    component::{
        ActiveTheme as _, Disableable as _, Selectable as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{InputState, NumberInput, StepAction},
        popover::Popover,
        v_flex,
    },
    *,
};
use rust_i18n::t;
use uuid::Uuid;

/// The DOM's row step is the base tick times a factor from `MIN` to `MAX`.
/// `MIN` is also the factor of a cycle that has none saved.
pub(super) const MIN: u32 = 1;
const MAX: u32 = 1_000_000;
const PRESETS: [u32; 7] = [1, 2, 5, 10, 25, 50, 100];
const WIDTH: Rems = rems(12.);

/// One step down or up, within the range.
pub(super) fn stepped(compression: u32, action: StepAction) -> u32 {
    match action {
        StepAction::Decrement => compression.saturating_sub(1).max(MIN),
        StepAction::Increment => compression.saturating_add(1).min(MAX),
    }
}

/// A whole number within the range, or `None`.
pub(super) fn parse(text: &str) -> Option<u32> {
    text.trim().parse::<u32>().ok().and_then(in_range)
}

/// A saved factor may come from an older range.
pub(super) fn in_range(compression: u32) -> Option<u32> {
    (MIN..=MAX).contains(&compression).then_some(compression)
}

/// Where a cycle's last chosen factor is kept between runs.
pub(super) fn key(cycle_id: Uuid) -> String {
    format!("synthetic_dom.compression.{cycle_id}")
}

pub(super) enum CompressionEvent {
    OpenChanged(bool),
    Chosen(u32),
}

type OnEvent = Rc<dyn Fn(&CompressionEvent, &mut Window, &mut App)>;

/// The factor on a button; it opens a number field and the presets.
/// The field's steps and Enter reach the DOM through its `InputState`.
#[derive(IntoElement)]
pub(super) struct CompressionPicker {
    pub(super) compression: u32,
    pub(super) is_open: bool,
    /// While the cycle's saved factor is read. Rendered still, so a closing
    /// popover hands focus back.
    pub(super) disabled: bool,
    pub(super) input: Entity<InputState>,
    pub(super) on_event: OnEvent,
}

impl RenderOnce for CompressionPicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let on_open = self.on_event.clone();
        let presets = PRESETS.into_iter().map(|preset| {
            let on_event = self.on_event.clone();
            Button::new(("dom-compression-preset", preset as usize))
                .ghost()
                .xsmall()
                .label(factor(preset))
                .selected(preset == self.compression)
                .on_click(move |_, window, cx| {
                    on_event(&CompressionEvent::Chosen(preset), window, cx)
                })
        });
        let label = t!("SyntheticDom.compression").to_string();
        let content = v_flex()
            .gap_2()
            .child(
                NumberInput::new(&self.input)
                    .xsmall()
                    .accessibility_label(label.clone())
                    .prefix(div().text_color(cx.theme().muted_foreground).child("×")),
            )
            .child(h_flex().flex_wrap().gap_1().children(presets));
        Popover::new("dom-compression")
            .anchor(Anchor::TopRight)
            .open(self.is_open)
            .on_open_change(move |open, window, cx| {
                on_open(&CompressionEvent::OpenChanged(*open), window, cx)
            })
            .track_focus(&self.input.focus_handle(cx))
            .trigger(
                Button::new("dom-compression-trigger")
                    .ghost()
                    .xsmall()
                    .label(factor(self.compression))
                    .dropdown_caret(true)
                    .disabled(self.disabled)
                    .tooltip(label),
            )
            .w(WIDTH)
            .child(content)
    }
}

fn factor(compression: u32) -> String {
    format!("×{compression}")
}

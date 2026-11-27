use std::f32::consts::FRAC_1_SQRT_2;

use gpui_kit::{
    component::{ActiveTheme, h_flex, v_flex},
    *,
};

const BORDER: Pixels = px(1.);
const HEADER_HEIGHT: Rems = rems(2.);

/// A bordered box with rounded corners and an optional header.
///
/// GPUI clips only to a rectangle, so content is clipped to one that fits
/// inside the border's inner arc. Only the header reaches the border.
#[derive(IntoElement)]
pub(crate) struct Frame {
    header: Option<AnyElement>,
    content: AnyElement,
}

impl Frame {
    pub(crate) fn new(content: impl IntoElement) -> Self {
        Self {
            header: None,
            content: content.into_any_element(),
        }
    }

    pub(crate) fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }
}

impl RenderOnce for Frame {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (radius, fill, border) = (theme.radius, theme.background, theme.border);
        let inner_radius = (radius - BORDER).max(Pixels::ZERO);
        let inset = (inner_radius * (1. - FRAC_1_SQRT_2)).ceil();
        let header = self.header.map(|header| {
            h_flex()
                .flex_none()
                .h(HEADER_HEIGHT)
                .px_2()
                .overflow_hidden()
                .rounded_t(inner_radius)
                .bg(theme.muted)
                .text_sm()
                .text_color(theme.muted_foreground)
                .child(header)
        });
        // One quad: `bg` + `border` on a div are two, and the background bleeds
        // through the antialiased edge.
        let outline = canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                window.paint_quad(quad(
                    bounds,
                    radius,
                    fill,
                    BORDER,
                    border,
                    BorderStyle::Solid,
                ));
            },
        )
        .absolute()
        .inset_0();

        // A margin, not padding: the clip follows the element's bounds.
        v_flex()
            .relative()
            .size_full()
            .p(BORDER)
            .child(outline)
            .children(header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .m(inset)
                    .overflow_hidden()
                    .child(self.content),
            )
    }
}

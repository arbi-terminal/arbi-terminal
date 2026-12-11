use gpui_kit::{
    component::plot::{
        PlotLabel,
        label::{TEXT_GAP, TEXT_SIZE, Text, measure_text_width},
    },
    *,
};
use rust_decimal::{Decimal, RoundingStrategy};

const TAG_RADIUS: Pixels = px(2.);

/// A value and its label on the value axis.
pub(super) struct ValueTag {
    pub(super) value: Decimal,
    pub(super) label: SharedString,
}

impl ValueTag {
    pub(super) fn new(value: Decimal, decimals: u32) -> Self {
        Self {
            value,
            label: decimal_label(value, decimals),
        }
    }
}

/// How a tag on an axis is drawn.
#[derive(Clone, Copy)]
pub(super) struct TagStyle {
    pub(super) fill: Hsla,
    pub(super) border: Hsla,
    pub(super) text: Hsla,
}

/// Half away from zero, as trading screens do. Never `-0`.
pub(super) fn rounded(value: Decimal, decimals: u32) -> Decimal {
    value
        .round_dp_with_strategy(decimals, RoundingStrategy::MidpointAwayFromZero)
        .normalize()
}

/// `rounded`: `Display` alone cuts the digits off.
pub(super) fn decimal_label(value: Decimal, decimals: u32) -> SharedString {
    let rounded = rounded(value, decimals);
    let decimals = decimals as usize;
    format!("{rounded:.decimals$}").into()
}

fn paint_tag(tag: Bounds<Pixels>, style: TagStyle, window: &mut Window) {
    window.paint_quad(quad(
        tag,
        TAG_RADIUS,
        style.fill,
        px(1.),
        style.border,
        BorderStyle::Solid,
    ));
}

/// A tag across the value axis, level with `y` from the area's top; none
/// when `y` is off the area, as for a value out of range. The text sits where
/// the axis puts its labels.
pub(super) fn paint_value_tag(
    label: &SharedString,
    y: Option<f32>,
    style: TagStyle,
    area: Bounds<Pixels>,
    element: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(y) = y.filter(|y| (0. ..=area.size.height.as_f32()).contains(y)) else {
        return;
    };
    let middle = area.top() + px(y);
    let half = px(TEXT_SIZE / 2. + TEXT_GAP);
    let tag = Bounds::from_corners(
        point(area.right(), middle - half),
        point(element.right(), middle + half),
    );
    paint_tag(tag, style, window);
    let origin = point(area.size.width + px(TEXT_GAP), px(y) - px(TEXT_SIZE / 2.));
    PlotLabel::new(vec![Text::new(label.clone(), origin, style.text)]).paint(&area, window, cx);
}

/// A tag on the time axis, centred on `x` from the area's left and kept
/// inside the element.
pub(super) fn paint_time_tag(
    label: &SharedString,
    x: Pixels,
    style: TagStyle,
    area: Bounds<Pixels>,
    element: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let half_width = px(measure_text_width(label, px(TEXT_SIZE), window) / 2. + TEXT_GAP * 2.);
    // Where the axis puts its labels.
    let text_top = area.size.height + px(TEXT_GAP * 3.);
    let centre = (area.left() + x)
        .max(element.left() + half_width)
        .min(element.right() - half_width);
    let tag = Bounds::from_corners(
        point(centre - half_width, area.top() + text_top - px(TEXT_GAP)),
        point(
            centre + half_width,
            area.top() + text_top + px(TEXT_SIZE + TEXT_GAP),
        ),
    );
    paint_tag(tag, style, window);
    let origin = point(centre - area.left(), text_top);
    PlotLabel::new(vec![
        Text::new(label.clone(), origin, style.text).align(TextAlign::Center),
    ])
    .paint(&area, window, cx);
}

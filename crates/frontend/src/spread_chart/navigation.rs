//! How the mouse moves the view: each gesture takes the view as it is and
//! gives the next one.

use gpui_kit::*;
use rust_decimal::{Decimal, prelude::FromPrimitive as _};

use super::{scales::Scales, viewport::Viewport};

/// One wheel line zooms by this factor.
const ZOOM_STEP: f64 = 1.15;
/// One wheel line pans by this share of the visible span.
const PAN_SHARE: f64 = 0.1;
/// Pixel wheels (touchpads) give this many pixels per line.
const PIXELS_PER_LINE: f32 = 20.;
const MIN_FRAME: Pixels = px(4.);

/// A mouse drag in the plot.
#[derive(Clone, Copy)]
pub(super) enum Drag {
    /// Along both axes: the line follows the hand.
    Pan { last: Point<Pixels> },
    Frame {
        from: Point<Pixels>,
        to: Point<Pixels>,
    },
}

/// The cursor moved from `last` to `to` while panning. `values` is the range
/// seen before this move, fitted or the user's; without one only time moves.
pub(super) fn panned(
    mut viewport: Viewport,
    values: Option<(Decimal, Decimal)>,
    len: usize,
    area: Size<Pixels>,
    last: Point<Pixels>,
    to: Point<Pixels>,
) -> Viewport {
    if let Some(values) = values {
        let height = area.height.as_f32().max(1.);
        let rise = (to.y - last.y).as_f32() / height;
        if let Some(share) = Decimal::from_f32(rise).filter(|share| !share.is_zero()) {
            viewport = viewport.pan_values(share, values);
        }
    }
    let width = area.width.as_f32().max(1.);
    let shift = f64::from((to.x - last.x).as_f32() / width);
    viewport.pan(-shift * viewport.span(), len)
}

/// Zoomed to what the frame from `from` to `to` showed, cut to the area.
/// `None` for a frame thinner than `MIN_FRAME` either way (a slip, not a
/// zoom), or when its values cannot be worked out.
pub(super) fn framed(
    viewport: Viewport,
    values: (Decimal, Decimal),
    len: usize,
    area: Bounds<Pixels>,
    from: Point<Pixels>,
    to: Point<Pixels>,
) -> Option<Viewport> {
    if (to.x - from.x).abs() < MIN_FRAME || (to.y - from.y).abs() < MIN_FRAME {
        return None;
    }
    let scales = Scales::new(area.size, &viewport, values);
    let local = |position: Point<Pixels>| {
        let x = (position.x - area.left())
            .as_f32()
            .max(0.)
            .min(scales.width());
        let y = (position.y - area.top())
            .max(Pixels::ZERO)
            .min(area.size.height);
        (scales.index(x), scales.value(y.as_f32()))
    };
    let ((start, top), (end, bottom)) = (local(from), local(to));
    let (top, bottom) = (top?, bottom?);
    Some(viewport.zoom_to((start, end), (top.min(bottom), top.max(bottom)), len))
}

/// The wheel over the value axis zooms the values around the cursor.
/// Unchanged when the cursor's value cannot be worked out.
pub(super) fn values_zoomed(
    viewport: Viewport,
    values: (Decimal, Decimal),
    area: Bounds<Pixels>,
    lines: f32,
    position: Point<Pixels>,
) -> Viewport {
    let scales = Scales::new(area.size, &viewport, values);
    let local = position - area.origin;
    scales
        .value(local.y.as_f32())
        .zip(Decimal::from_f64(zoom_factor(lines)))
        .map_or(viewport, |(anchor, factor)| {
            viewport.zoom_values(factor, anchor, values)
        })
}

/// The wheel over the area: Shift pans, Ctrl zooms time around the cursor,
/// and the wheel alone zooms it from the right edge.
pub(super) fn time_scrolled(
    viewport: Viewport,
    values: (Decimal, Decimal),
    len: usize,
    area: Bounds<Pixels>,
    lines: f32,
    event: &ScrollEvent,
) -> Viewport {
    if event.modifiers.shift {
        return viewport.pan(f64::from(lines) * PAN_SHARE * viewport.span(), len);
    }
    let anchor = if event.modifiers.control {
        let local = event.position - area.origin;
        Scales::new(area.size, &viewport, values).index(local.x.as_f32())
    } else {
        viewport.end()
    };
    viewport.zoom_time(zoom_factor(lines), anchor, len)
}

fn zoom_factor(lines: f32) -> f64 {
    ZOOM_STEP.powf(-f64::from(lines))
}

/// Wheel up is positive.
pub(super) fn wheel_lines(delta: &ScrollDelta) -> f32 {
    let (x, y) = match delta {
        ScrollDelta::Lines(lines) => (lines.x, lines.y),
        ScrollDelta::Pixels(pixels) => (
            pixels.x.as_f32() / PIXELS_PER_LINE,
            pixels.y.as_f32() / PIXELS_PER_LINE,
        ),
    };
    // Some systems turn Shift + wheel into a sideways scroll.
    if y != 0. { y } else { x }
}

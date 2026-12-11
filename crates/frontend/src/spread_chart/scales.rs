use std::{cell::Cell, rc::Rc};

use gpui_kit::*;
use rust_decimal::{
    Decimal,
    prelude::{FromPrimitive as _, ToPrimitive as _},
};

use super::viewport::Viewport;

/// Where the last frame drew the plot, in window coordinates: the whole
/// element and the area the line takes, without the axes' labels. The mouse
/// handlers read it.
#[derive(Clone, Copy)]
pub(super) struct PlotBounds {
    element: Bounds<Pixels>,
    pub(super) area: Bounds<Pixels>,
}

impl PlotBounds {
    pub(super) fn new(element: Bounds<Pixels>, area: Bounds<Pixels>) -> Self {
        Self { element, area }
    }

    pub(super) fn is_over_area(&self, position: Point<Pixels>) -> bool {
        self.area.contains(&position)
    }

    /// Right of the area, level with it: the value axis.
    pub(super) fn is_over_value_axis(&self, position: Point<Pixels>) -> bool {
        position.x > self.area.right()
            && position.x <= self.element.right()
            && position.y >= self.area.top()
            && position.y <= self.area.bottom()
    }
}

pub(super) type SharedPlotBounds = Rc<Cell<Option<PlotBounds>>>;

/// Index ↔ x and value ↔ y within the area, relative to its origin. Pixels
/// are `f32`; values stay `Decimal` up to the ratio that becomes a pixel.
#[derive(Clone, Copy)]
pub(super) struct Scales {
    width: f32,
    height: f32,
    start: f64,
    span: f64,
    min: Decimal,
    max: Decimal,
}

impl Scales {
    pub(super) fn new(
        area: Size<Pixels>,
        viewport: &Viewport,
        (min, max): (Decimal, Decimal),
    ) -> Self {
        Self {
            width: area.width.as_f32().max(1.),
            height: area.height.as_f32().max(1.),
            start: viewport.start(),
            span: viewport.span(),
            min,
            max,
        }
    }

    pub(super) fn width(&self) -> f32 {
        self.width
    }

    pub(super) fn x(&self, index: f64) -> f32 {
        ((index - self.start) / self.span * f64::from(self.width)) as f32
    }

    pub(super) fn index(&self, x: f32) -> f64 {
        self.start + f64::from(x) / f64::from(self.width) * self.span
    }

    pub(super) fn y(&self, value: Decimal) -> Option<f32> {
        let share = self
            .max
            .checked_sub(value)?
            .checked_div(self.max.checked_sub(self.min)?)?;
        Some(share.to_f32()? * self.height)
    }

    pub(super) fn value(&self, y: f32) -> Option<Decimal> {
        let share = Decimal::from_f32(y / self.height)?;
        self.max
            .checked_sub(self.max.checked_sub(self.min)?.checked_mul(share)?)
    }
}

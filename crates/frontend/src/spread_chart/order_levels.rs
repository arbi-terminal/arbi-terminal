//! The cycle's orders on the plot: per level a dashed line, a tag on the
//! value axis and a badge at the left edge, in the colour of the order's
//! side. Levels out of the value range are not shown.

use std::ops::Range;

use gpui_kit::{
    component::{
        ActiveTheme as _, h_flex,
        plot::{Grid, label::TEXT_GAP},
    },
    *,
};
use rust_i18n::t;

use super::{
    orders::CycleOrders,
    scales::Scales,
    tags::{TagStyle, decimal_label, paint_value_tag},
};
use crate::order_form::{LiveOrder, OrderActions, order_badge, side_color};

/// About a badge's height: an xsmall kit button (1.25 rem) in the frame's
/// padding and border. Badges closer than this are joined.
const BADGE_HEIGHT: Rems = rems(1.625);
/// Longer than the crosshair's dashes, so the two tell apart.
const LINE_DASHES: [Pixels; 2] = [px(6.), px(3.)];

/// The cycle's orders as the plot draws them.
pub(super) struct OrderLevels {
    /// Highest level first.
    orders: Vec<LiveOrder>,
    /// Of the levels' tags on the value axis.
    decimals: u32,
    actions: OrderActions,
}

impl OrderLevels {
    pub(super) fn new(orders: &CycleOrders, decimals: u32, actions: OrderActions) -> Self {
        Self {
            orders: orders.orders.clone(),
            decimals,
            actions,
        }
    }

    /// Under the spread line: it stays readable across them.
    pub(super) fn paint_lines(
        &self,
        scales: &Scales,
        area: Bounds<Pixels>,
        window: &mut Window,
        cx: &App,
    ) {
        for (y, order) in self.in_range(scales, area) {
            Grid::new()
                .y([y])
                .stroke(side_color(order.side, cx))
                .dash_array(&LINE_DASHES)
                .paint(&area, window);
        }
    }

    pub(super) fn paint_tags(
        &self,
        scales: &Scales,
        area: Bounds<Pixels>,
        element: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for (y, order) in self.in_range(scales, area) {
            let color = side_color(order.side, cx);
            let style = TagStyle {
                fill: cx.theme().background,
                border: color,
                text: color,
            };
            let label = decimal_label(order.price, self.decimals);
            paint_value_tag(&label, Some(y), style, area, element, window, cx);
        }
    }

    /// Laid out and placed, for the plot to paint. Each badge is centred on
    /// its level and kept inside the area; badges that would overlap there
    /// join the topmost.
    pub(super) fn badges(
        &self,
        scales: &Scales,
        area: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let height = BADGE_HEIGHT.to_pixels(window.rem_size()).as_f32();
        let (half, area_height) = (height / 2., area.size.height.as_f32());
        // Levels are sorted, so the ones in range, and each group, are a run.
        let mut groups: Vec<(f32, Range<usize>)> = Vec::new();
        for (ix, order) in self.orders.iter().enumerate() {
            let Some(y) = level_y(order, scales, area) else {
                continue;
            };
            let centre = y.min(area_height - half).max(half);
            match groups.last_mut() {
                Some((top, run)) if centre - *top < height => run.end = ix + 1,
                _ => groups.push((centre, ix..ix + 1)),
            }
        }
        let available = size(AvailableSpace::MinContent, AvailableSpace::MinContent);
        groups
            .into_iter()
            .filter_map(|(centre, run)| {
                let mut badge = self.badge(self.orders.get(run)?, cx)?;
                let laid_out = badge.layout_as_root(available, window, cx);
                let top = px(centre) - laid_out.height / 2.;
                let origin = point(area.left() + px(TEXT_GAP), area.top() + top);
                badge.prepaint_at(origin, window, cx);
                Some(badge)
            })
            .collect()
    }

    /// Top to bottom, with their y from the area's top.
    fn in_range(
        &self,
        scales: &Scales,
        area: Bounds<Pixels>,
    ) -> impl Iterator<Item = (f32, &LiveOrder)> {
        self.orders
            .iter()
            .filter_map(move |order| Some((level_y(order, scales, area)?, order)))
    }

    /// The group's badge in a frame over the plot. The frame takes every
    /// press on it, its label included: none may start a pan or a frame.
    /// `None` for an empty group.
    fn badge(&self, group: &[LiveOrder], cx: &App) -> Option<AnyElement> {
        let content = order_badge(
            group,
            &self.actions,
            t!("SpreadChart.orders_nearby").into(),
            cx,
        )?;
        let theme = cx.theme();
        Some(
            h_flex()
                .pl_0p5()
                .py_0p5()
                .rounded(theme.radius)
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_mouse_down(MouseButton::Right, |_, window, _| window.prevent_default())
                .child(content)
                .into_any_element(),
        )
    }
}

/// `None` out of the value range.
fn level_y(order: &LiveOrder, scales: &Scales, area: Bounds<Pixels>) -> Option<f32> {
    scales
        .y(order.price)
        .filter(|y| (0. ..=area.size.height.as_f32()).contains(y))
}

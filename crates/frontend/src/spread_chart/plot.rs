use std::ops::RangeInclusive;

use chrono::{DateTime, Utc};
use gpui_kit::{
    component::{
        ActiveTheme as _,
        plot::{
            AxisText, Curve, Grid, Plot as KitPlot, PlotAxis, PlotElement, PlotHover, TooltipState,
            axis_gutter,
            label::{TEXT_GAP, TEXT_SIZE, measure_text_width},
            shape::Line,
        },
    },
    *,
};
use rust_decimal::Decimal;

use super::{
    crosshair::{CrosshairOrder, order_button},
    history::{ChartPoint, local_time},
    order_levels::OrderLevels,
    orders::CycleOrders,
    scales::{PlotBounds, Scales, SharedPlotBounds},
    tags::{TagStyle, ValueTag, decimal_label, paint_time_tag, paint_value_tag, rounded},
    ticks::{index_ticks, value_ticks},
    viewport::Viewport,
};
use crate::order_form::OrderActions;

const X_TICKS: usize = 5;
const VALUE_TICKS: u32 = 5;
const CROSSHAIR_TIME: &str = "%d.%m.%Y %H:%M";
/// Tags show this many decimals more than the value axis's step.
const TAG_EXTRA_DECIMALS: u32 = 2;
const LINE_WIDTH: Pixels = px(2.);
const DOT_SIZE: Pixels = px(8.);
const GRID_OPACITY: f32 = 0.5;
const CROSSHAIR_DASHES: [Pixels; 2] = [px(4.), px(4.)];
const FRAME_FILL: f32 = 0.12;
const FRAME_BORDER: f32 = 0.6;

/// What the line and the crosshair need of a point: its label stays behind.
struct Drawn {
    ix: usize,
    timestamp: DateTime<Utc>,
    value: Decimal,
}

/// The spread line over the viewport: grid, time axis below, value axis on the
/// right with the live and the rightmost value's tags, the cycle's orders, a
/// frame being drawn, and a crosshair with its own tags.
pub(super) struct Plot {
    /// In index order.
    points: Vec<Drawn>,
    /// Indices of the points between the edges.
    inside: Option<RangeInclusive<usize>>,
    viewport: Viewport,
    values: (Decimal, Decimal),
    x_labels: Vec<(usize, SharedString)>,
    value_labels: Vec<(Decimal, SharedString)>,
    /// The latest point's value: the live price.
    live: Option<ValueTag>,
    /// The rightmost point in view, when it is not the latest.
    rightmost: Option<ValueTag>,
    tag_decimals: u32,
    orders: Option<OrderLevels>,
    /// The cursor is on the plot, not just left it: the kit keeps the last
    /// hover while it fades out, and the crosshair should go at once.
    hovered: bool,
    frame: Option<(Point<Pixels>, Point<Pixels>)>,
    interactive: bool,
    order: Option<CrosshairOrder>,
    shared_bounds: SharedPlotBounds,
    /// Set in `prepaint`, once the labels are measured.
    laid_out: Option<(Bounds<Pixels>, Scales)>,
}

impl Plot {
    pub(super) fn new(
        points: &[ChartPoint],
        viewport: Viewport,
        values: (Decimal, Decimal),
        label_origin: usize,
        shared_bounds: SharedPlotBounds,
    ) -> Self {
        let len = points.len();
        let drawn = viewport
            .drawn(len)
            .map(|range| {
                range
                    .filter_map(|ix| {
                        let point = points.get(ix)?;
                        Some(Drawn {
                            ix,
                            timestamp: point.timestamp,
                            value: point.value,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let x_labels = index_ticks(viewport.start(), viewport.end(), X_TICKS, len, label_origin)
            .into_iter()
            .filter_map(|ix| Some((ix, points.get(ix)?.label.clone())))
            .collect();
        let (ticks, decimals) = value_ticks(values.0, values.1, VALUE_TICKS);
        let value_labels = ticks
            .into_iter()
            .map(|tick| (tick, decimal_label(tick, decimals)))
            .collect();
        let tag_decimals = decimals.saturating_add(TAG_EXTRA_DECIMALS);
        let tag = |point: &ChartPoint| ValueTag::new(point.value, tag_decimals);
        let inside = viewport.inside(len);
        let rightmost = inside
            .as_ref()
            .map(|inside| *inside.end())
            .filter(|&ix| ix + 1 < len)
            .and_then(|ix| points.get(ix))
            .map(tag);
        Self {
            points: drawn,
            inside,
            viewport,
            values,
            x_labels,
            value_labels,
            live: points.last().map(tag),
            rightmost,
            tag_decimals,
            orders: None,
            hovered: false,
            frame: None,
            interactive: true,
            order: None,
            shared_bounds,
            laid_out: None,
        }
    }

    /// The frame the user is drawing, corner to corner, in window coordinates.
    pub(super) fn frame(mut self, frame: Option<(Point<Pixels>, Point<Pixels>)>) -> Self {
        self.frame = frame;
        self
    }

    /// Off while dragging: the crosshair would follow the drag.
    pub(super) fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// `None` without a cycle.
    pub(super) fn orders(mut self, orders: Option<(&CycleOrders, OrderActions)>) -> Self {
        self.orders =
            orders.map(|(orders, actions)| OrderLevels::new(orders, self.tag_decimals, actions));
        self
    }

    /// Without it the crosshair has no «+».
    pub(super) fn order(mut self, order: Option<CrosshairOrder>) -> Self {
        self.order = order;
        self
    }

    fn paint_frame(&self, area: Bounds<Pixels>, color: Hsla, window: &mut Window) {
        let Some((a, b)) = self.frame else {
            return;
        };
        let top_left = point(a.x.min(b.x), a.y.min(b.y));
        let bottom_right = point(a.x.max(b.x), a.y.max(b.y));
        let frame = Bounds::from_corners(top_left, bottom_right).intersect(&area);
        window.paint_quad(quad(
            frame,
            Pixels::ZERO,
            color.opacity(FRAME_FILL),
            px(1.),
            color.opacity(FRAME_BORDER),
            BorderStyle::Solid,
        ));
    }
}

impl KitPlot for Plot {
    /// The order badges are the children: laid out with this frame's scales,
    /// they never lag behind the line.
    fn prepaint(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        // A tag shows a value in range, never wider than the range's edges;
        // one out of range is hidden and must not widen the axis.
        let tag_edges =
            [self.values.0, self.values.1].map(|value| decimal_label(value, self.tag_decimals));
        let label_width = self
            .value_labels
            .iter()
            .map(|(_, label)| label)
            .chain(&tag_edges)
            .map(|label| measure_text_width(label, px(TEXT_SIZE), window))
            .fold(0., f32::max);
        let axis_width = px(label_width + TEXT_GAP * 3.);
        let area = Bounds {
            origin: bounds.origin,
            size: size(
                (bounds.size.width - axis_width).max(Pixels::ZERO),
                (bounds.size.height - px(axis_gutter(px(TEXT_SIZE)))).max(Pixels::ZERO),
            ),
        };
        let scales = Scales::new(area.size, &self.viewport, self.values);
        self.laid_out = Some((area, scales));
        self.shared_bounds.set(Some(PlotBounds::new(bounds, area)));
        self.orders
            .as_ref()
            .map(|orders| orders.badges(&scales, area, window, cx))
            .unwrap_or_default()
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let Some((area, scales)) = self.laid_out else {
            return;
        };
        let theme = cx.theme();
        let (stroke, grid, border, label_color, background) = (
            theme.chart_2,
            theme.chart_grid,
            theme.border,
            theme.muted_foreground,
            theme.background,
        );

        let columns: Vec<f32> = self
            .x_labels
            .iter()
            .map(|(ix, _)| scales.x(*ix as f64))
            .collect();
        let rows: Vec<(f32, SharedString)> = self
            .value_labels
            .iter()
            .filter_map(|(value, label)| Some((scales.y(*value)?, label.clone())))
            .collect();
        Grid::new()
            .x(columns.iter().copied())
            .y(rows.iter().map(|(y, _)| *y))
            .stroke(grid.opacity(GRID_OPACITY))
            .paint(&area, window);
        if let Some(orders) = &self.orders {
            orders.paint_lines(&scales, area, window, cx);
        }

        let line = Line::new()
            .data(self.points.iter().map(|point| (point.ix, point.value)))
            .x(move |(ix, _)| Some(scales.x(*ix as f64)))
            .y(move |(_, value)| scales.y(*value))
            .stroke(stroke)
            .stroke_width(LINE_WIDTH)
            .curve(Curve::Linear);
        let line = if self.points.len() == 1 {
            line.dot().dot_size(DOT_SIZE).dot_fill(stroke)
        } else {
            line
        };
        window.with_content_mask(Some(ContentMask { bounds: area }), |window| {
            line.paint(&area, window)
        });

        let half_label = TEXT_SIZE / 2.;
        let x_texts = self.x_labels.iter().zip(&columns).map(|((_, label), x)| {
            AxisText::new(label.clone(), px(*x), label_color).align(TextAlign::Center)
        });
        // Labels at the very top or bottom would leave the plot.
        let max_label_y = area.size.height.as_f32() - half_label;
        let y_texts = rows.into_iter().map(|(y, label)| {
            AxisText::new(label, px(y.min(max_label_y).max(half_label)), label_color)
        });
        PlotAxis::new()
            .stroke(border)
            .x(area.size.height)
            .x_label(x_texts)
            .y(area.size.width)
            .y_axis(true)
            .y_label(y_texts)
            .paint(&area, window, cx);

        // Under the spread's own tags: the live value stays on top.
        if let Some(orders) = &self.orders {
            orders.paint_tags(&scales, area, bounds, window, cx);
        }
        if let Some(tag) = &self.rightmost {
            let style = TagStyle {
                fill: background,
                border: stroke,
                text: stroke,
            };
            let y = scales.y(tag.value);
            paint_value_tag(&tag.label, y, style, area, bounds, window, cx);
        }
        if let Some(tag) = &self.live {
            let style = TagStyle {
                fill: stroke,
                border: stroke,
                text: background,
            };
            let y = scales.y(tag.value);
            paint_value_tag(&tag.label, y, style, area, bounds, window, cx);
        }

        self.paint_frame(area, stroke, window);
    }

    fn id(&self) -> Option<ElementId> {
        Some("spread-chart-plot".into())
    }

    fn interactive(&self) -> bool {
        self.interactive
    }

    fn tooltip_state(
        &self,
        position: Point<Pixels>,
        _: Bounds<Pixels>,
        _: &App,
    ) -> Option<TooltipState> {
        let (area, scales) = self.laid_out?;
        let local_area = Bounds {
            origin: Point::default(),
            size: area.size,
        };
        if !local_area.contains(&position) {
            return None;
        }
        // Only points between the edges: the extra ones past them sit under
        // the axis.
        let inside = self.inside.as_ref()?;
        let index = scales.index(position.x.as_f32()).round();
        if index < 0. {
            return None;
        }
        let ix = (index as usize).max(*inside.start()).min(*inside.end());
        let drawn_ix = self
            .points
            .binary_search_by_key(&ix, |point| point.ix)
            .ok()?;
        let x = scales.x(self.points.get(drawn_ix)?.ix as f64);
        Some(TooltipState::new(
            drawn_ix,
            point(px(x), position.y),
            Vec::new(),
        ))
    }

    fn hover(&mut self, hover: Option<&PlotHover>, _: &mut Window, _: &mut App) {
        self.hovered = hover.is_some_and(PlotHover::is_hovered);
    }

    /// The crosshair: a vertical line on the nearest point, a horizontal one
    /// at the cursor, the cursor's value on the right axis with a «+» beside
    /// it and the point's time below. It replaces the kit's tooltip box, and
    /// goes as soon as the cursor leaves.
    fn tooltip(
        &self,
        state: &TooltipState,
        cursor: Point<Pixels>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        if !self.hovered {
            return None;
        }
        let (area, scales) = self.laid_out?;
        let point_at = self.points.get(state.index)?;
        let theme = cx.theme();
        let color = theme.muted_foreground;
        let style = TagStyle {
            fill: color,
            border: color,
            text: theme.background,
        };
        let (x, y) = (state.cross_line.x, cursor.y);
        let time = local_time(point_at.timestamp, CROSSHAIR_TIME);
        // The «+» orders at the level its tag shows.
        let level = scales
            .value(y.as_f32())
            .map(|value| rounded(value, self.tag_decimals));
        let value = level.map(|level| decimal_label(level, self.tag_decimals));
        let order = level
            .zip(value.clone())
            .zip(self.order.as_ref())
            .map(|((level, label), order)| order_button(order, level, &label, y, area, bounds));
        let crosshair = canvas(
            |_, _, _| {},
            move |_, _, window, cx| {
                Grid::new()
                    .x([x])
                    .y([y])
                    .stroke(color)
                    .dash_array(&CROSSHAIR_DASHES)
                    .paint(&area, window);
                if let Some(value) = &value {
                    paint_value_tag(value, Some(y.as_f32()), style, area, bounds, window, cx);
                }
                paint_time_tag(&time, x, style, area, bounds, window, cx);
            },
        )
        .size_full();
        Some(
            div()
                .size_full()
                .child(crosshair)
                .children(order)
                .into_any_element(),
        )
    }
}

/// How many decimals the value tags show for this value range.
pub(super) fn tag_decimals(values: (Decimal, Decimal)) -> u32 {
    let (_, decimals) = value_ticks(values.0, values.1, VALUE_TICKS);
    decimals.saturating_add(TAG_EXTRA_DECIMALS)
}

impl IntoElement for Plot {
    type Element = PlotElement<Self>;

    fn into_element(self) -> Self::Element {
        PlotElement::new(self)
    }
}

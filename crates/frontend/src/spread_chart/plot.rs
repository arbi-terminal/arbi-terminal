use std::{cell::Cell, ops::RangeInclusive, rc::Rc};

use backend::api::OrderKind;
use chrono::{DateTime, Local, Utc};
use gpui_kit::{
    component::{
        ActiveTheme as _, IconName, Sizable as _,
        button::Button,
        plot::{
            AxisText, Curve, Grid, Plot as KitPlot, PlotAxis, PlotElement, PlotHover, PlotLabel,
            TooltipState, axis_gutter,
            label::{TEXT_GAP, TEXT_SIZE, Text, measure_text_width},
            shape::Line,
        },
    },
    *,
};
use rust_decimal::{
    Decimal, RoundingStrategy,
    prelude::{FromPrimitive as _, ToPrimitive as _},
};
use rust_i18n::t;

use super::{
    ticks::{index_ticks, value_ticks},
    viewport::Viewport,
};

const X_TICKS: usize = 5;
const VALUE_TICKS: u32 = 5;
const CROSSHAIR_TIME: &str = "%d.%m.%Y %H:%M";
/// Tags show this many decimals more than the value axis's step.
const TAG_EXTRA_DECIMALS: u32 = 2;
const TAG_RADIUS: Pixels = px(2.);
const LINE_WIDTH: Pixels = px(2.);
const DOT_SIZE: Pixels = px(8.);
const GRID_OPACITY: f32 = 0.5;
const CROSSHAIR_DASHES: [Pixels; 2] = [px(4.), px(4.)];
/// The crosshair's order buttons: TP and SL show while it is hovered.
const ORDER_GROUP: &str = "spread-chart-crosshair-orders";
const FRAME_FILL: f32 = 0.12;
const FRAME_BORDER: f32 = 0.6;

/// A point as drawn: its axis label is formatted once per load, not on every paint.
#[derive(Clone)]
pub(super) struct ChartPoint {
    pub(super) label: SharedString,
    pub(super) timestamp: DateTime<Utc>,
    pub(super) value: Decimal,
}

pub(super) fn local_time(timestamp: DateTime<Utc>, format: &str) -> SharedString {
    timestamp
        .with_timezone(&Local)
        .format(format)
        .to_string()
        .into()
}

/// Where the last frame drew the plot, in window coordinates: the whole
/// element and the area the line takes, without the axes' labels. The mouse
/// handlers read it.
#[derive(Clone, Copy)]
pub(super) struct PlotBounds {
    element: Bounds<Pixels>,
    pub(super) area: Bounds<Pixels>,
}

impl PlotBounds {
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

/// A value and its label on the value axis.
struct ValueTag {
    value: Decimal,
    label: SharedString,
}

/// How a tag on an axis is drawn.
#[derive(Clone, Copy)]
struct TagStyle {
    fill: Hsla,
    border: Hsla,
    text: Hsla,
}

/// Opens an order of the kind at the level.
pub(super) type OrderAt = Rc<dyn Fn(&(Decimal, OrderKind), &mut Window, &mut App)>;

/// The «+» by the crosshair's value tag: an order at that level.
pub(super) struct CrosshairOrder {
    pub(super) on_click: OrderAt,
    /// Take profit and stop loss beside «+» while the cursor is on it.
    pub(super) exits: bool,
}

/// The spread line over the viewport: grid, time axis below, value axis on the
/// right with the live and the rightmost value's tags, a frame being drawn,
/// and a crosshair with its own tags.
pub(super) struct Plot {
    /// The drawn points with their indices, in order.
    points: Vec<(usize, ChartPoint)>,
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
                    .filter_map(|ix| Some((ix, points.get(ix)?.clone())))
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
        let tag = |point: &ChartPoint| ValueTag {
            value: point.value,
            label: decimal_label(point.value, tag_decimals),
        };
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
    fn prepaint(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        _: &mut App,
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
        self.laid_out = Some((area, Scales::new(area.size, &self.viewport, self.values)));
        self.shared_bounds.set(Some(PlotBounds {
            element: bounds,
            area,
        }));
        Vec::new()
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

        let line = Line::new()
            .data(self.points.iter().map(|(ix, point)| (*ix, point.value)))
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
        let drawn_ix = self.points.binary_search_by_key(&ix, |(ix, _)| *ix).ok()?;
        let (ix, _) = self.points.get(drawn_ix)?;
        let x = scales.x(*ix as f64);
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
        let (_, point_at) = self.points.get(state.index)?;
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

/// Inside the area, just left of the value tag and level with it.
fn order_button(
    order: &CrosshairOrder,
    level: Decimal,
    label: &str,
    y: Pixels,
    area: Bounds<Pixels>,
    element: Bounds<Pixels>,
) -> Div {
    // No tooltips: one is built once and keeps its level while the button
    // follows the cursor. The value tag beside them shows the level.
    let on_click = order.on_click.clone();
    let entry = Button::new("spread-chart-crosshair-order")
        .xsmall()
        .icon(IconName::Plus)
        .accessibility_label(t!("SpreadChart.order_at_level", level = label).to_string())
        .on_click(move |_, window, cx| on_click(&(level, OrderKind::Open), window, cx));
    // Left of «+», so a quick click on it still opens an entry.
    let exit = |kind: OrderKind, id: &'static str, text: String, name: String| {
        let on_click = order.on_click.clone();
        div()
            .invisible()
            .group_hover(ORDER_GROUP, |style| style.visible())
            .child(
                Button::new(id)
                    .xsmall()
                    .label(text)
                    .accessibility_label(name)
                    .on_click(move |_, window, cx| on_click(&(level, kind), window, cx)),
            )
    };
    let exits = order.exits.then(|| {
        [
            exit(
                OrderKind::StopLoss,
                "spread-chart-crosshair-stop-loss",
                t!("SpreadChart.stop_loss").to_string(),
                t!("SpreadChart.stop_loss_at_level", level = label).to_string(),
            ),
            exit(
                OrderKind::TakeProfit,
                "spread-chart-crosshair-take-profit",
                t!("SpreadChart.take_profit").to_string(),
                t!("SpreadChart.take_profit_at_level", level = label).to_string(),
            ),
        ]
    });
    let half = px(TEXT_SIZE / 2. + TEXT_GAP);
    div()
        .group(ORDER_GROUP)
        .absolute()
        .top(area.top() - element.top() + y - half)
        .right(element.right() - area.right() + px(TEXT_GAP))
        .h(half + half)
        .flex()
        .items_center()
        .gap_1()
        .children(exits.into_iter().flatten())
        .child(entry)
}

/// How many decimals the value tags show for this value range.
pub(super) fn tag_decimals(values: (Decimal, Decimal)) -> u32 {
    let (_, decimals) = value_ticks(values.0, values.1, VALUE_TICKS);
    decimals.saturating_add(TAG_EXTRA_DECIMALS)
}

/// Half away from zero, as trading screens do. Never `-0`.
pub(super) fn rounded(value: Decimal, decimals: u32) -> Decimal {
    value
        .round_dp_with_strategy(decimals, RoundingStrategy::MidpointAwayFromZero)
        .normalize()
}

/// `rounded`: `Display` alone cuts the digits off.
fn decimal_label(value: Decimal, decimals: u32) -> SharedString {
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
fn paint_value_tag(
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
fn paint_time_tag(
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

impl IntoElement for Plot {
    type Element = PlotElement<Self>;

    fn into_element(self) -> Self::Element {
        PlotElement::new(self)
    }
}

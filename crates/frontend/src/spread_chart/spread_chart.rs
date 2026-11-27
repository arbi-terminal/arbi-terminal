use std::{cmp::Ordering, rc::Rc};

use backend::api::{
    OrderKind, TradeDirection,
    si::{
        errors::Error as SIError,
        queries::GetFormulaHistory,
        results::{FormulaHistory, Spread},
    },
};
use chrono::Utc;
use gpui_kit::{
    component::{
        ActiveTheme as _, Disableable as _, IconName, Selectable as _, Sizable as _,
        button::{Button, ButtonGroup, ButtonVariants as _},
        h_flex,
        menu::DropdownMenu as _,
        spinner::Spinner,
    },
    *,
};
use rust_decimal::{Decimal, prelude::FromPrimitive as _};
use rust_i18n::t;
use tracing::warn;
use uuid::Uuid;

use super::{
    history_query::history_query,
    plot::{
        ChartPoint, CrosshairOrder, Plot, PlotBounds, Scales, SharedPlotBounds, local_time,
        rounded, tag_decimals,
    },
    series::{Point as SeriesPoint, SPREAD_VARIABLE, Series, value_range},
    timeframe::Timeframe,
    viewport::Viewport,
};
use crate::{
    BackendAPI,
    components::Frame,
    models::{Cycles, LiveSpreads, SelectedSpread, Selection, Watcher},
    order_form::{self, Target},
};

const DAY_LABEL: &str = "%d.%m.%y";
const TIME_LABEL: &str = "%d.%m %H:%M";
/// One wheel line zooms by this factor.
const ZOOM_STEP: f64 = 1.15;
/// One wheel line pans by this share of the visible span.
const PAN_SHARE: f64 = 0.1;
/// Pixel wheels (touchpads) give this many pixels per line.
const PIXELS_PER_LINE: f32 = 20.;
const MIN_FRAME: Pixels = px(4.);

enum History {
    Loading,
    Failed,
    Loaded {
        points: Vec<ChartPoint>,
        viewport: Viewport,
        older: Older,
        /// Index of the first point of the first load: time labels count
        /// their steps from it, so older points put in front do not move them.
        first_loaded: usize,
    },
}

/// Whether history older than the loaded can still be fetched.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Older {
    Available,
    Loading,
    /// The service had nothing older.
    Exhausted,
    /// Not retried by itself, or every move would send a request; a reload
    /// starts over.
    Failed,
}

/// One load of the shown spread's history: another spread or timeframe
/// replaces it, and with it the answers of its loads (the requests
/// themselves still run to the end).
struct Shown {
    spread: Rc<Spread>,
    timeframe: Timeframe,
    history: History,
    _history_task: Task<()>,
    /// Kept until the next older load replaces it, never dropped from its own
    /// answer.
    _older_task: Option<Task<()>>,
}

/// A mouse drag in the plot.
#[derive(Clone, Copy)]
enum Drag {
    /// Along both axes: the line follows the hand.
    Pan { last: Point<Pixels> },
    Frame {
        from: Point<Pixels>,
        to: Point<Pixels>,
    },
}

/// The selected spread's `spread` series over its recent history.
pub(crate) struct SpreadChart {
    backend_api: BackendAPI,
    selected_spread: Entity<SelectedSpread>,
    live_spreads: Entity<LiveSpreads>,
    cycles: Entity<Cycles>,
    shown: Option<Shown>,
    /// Where «+ Order» sends the shown spread's orders; `None` with no spread.
    order_target: Option<Target>,
    drag: Option<Drag>,
    plot_bounds: SharedPlotBounds,
    _selected_spread_changed: Subscription,
    _live_spreads_changed: Subscription,
    _cycles_changed: Subscription,
}

impl SpreadChart {
    pub(crate) fn new(
        backend_api: BackendAPI,
        selected_spread: Entity<SelectedSpread>,
        live_spreads: Entity<LiveSpreads>,
        cycles: Entity<Cycles>,
        cx: &mut Context<Self>,
    ) -> Self {
        let selected_spread_changed = cx.observe(&selected_spread, |chart, _, cx| {
            chart.show_selected_spread(cx)
        });
        let live_spreads_changed =
            cx.observe(&live_spreads, |chart, _, cx| chart.live_spread_changed(cx));
        let cycles_changed = cx.observe(&cycles, |chart, _, cx| chart.update_order_target(cx));
        let mut chart = Self {
            backend_api,
            selected_spread,
            live_spreads,
            cycles,
            shown: None,
            order_target: None,
            drag: None,
            plot_bounds: SharedPlotBounds::default(),
            _selected_spread_changed: selected_spread_changed,
            _live_spreads_changed: live_spreads_changed,
            _cycles_changed: cycles_changed,
        };
        chart.show_selected_spread(cx);
        chart
    }

    /// A new spread starts at its own timeframe; the same spread again keeps
    /// its history and the user's timeframe.
    fn show_selected_spread(&mut self, cx: &mut Context<Self>) {
        let Some(spread) = self.selected_spread.read(cx).spread().cloned() else {
            self.shown = None;
            self.watch(None, cx);
            self.update_order_target(cx);
            cx.notify();
            return;
        };
        if self
            .shown
            .as_ref()
            .is_some_and(|shown| shown.spread.id == spread.id)
        {
            return;
        }
        let timeframe = Timeframe::from_spread(&spread);
        self.show(spread, timeframe, cx);
    }

    fn set_timeframe(&mut self, timeframe: Timeframe, cx: &mut Context<Self>) {
        let Some(shown) = &self.shown else {
            return;
        };
        if shown.timeframe != timeframe {
            let spread = shown.spread.clone();
            self.show(spread, timeframe, cx);
        }
    }

    /// Moves the view, loads nothing: moving right is away from older history.
    fn go_to_current(&mut self, cx: &mut Context<Self>) {
        if let Some(Shown {
            history: History::Loaded {
                points, viewport, ..
            },
            ..
        }) = &mut self.shown
        {
            *viewport = viewport.to_latest(points.len());
            self.drag = None;
            cx.notify();
        }
    }

    /// Loads the history afresh, up to now; the view resets when it arrives.
    fn show(&mut self, spread: Rc<Spread>, timeframe: Timeframe, cx: &mut Context<Self>) {
        let query = history_query(&spread, timeframe, Utc::now());
        let history_task = self.load_history(query, cx);
        self.watch(Some(spread.id), cx);
        self.shown = Some(Shown {
            spread,
            timeframe,
            history: History::Loading,
            _history_task: history_task,
            _older_task: None,
        });
        self.drag = None;
        self.update_order_target(cx);
        cx.notify();
    }

    /// Kept, not worked out in render: the chart redraws only when the
    /// button's state changes, not on every cycle update.
    fn update_order_target(&mut self, cx: &mut Context<Self>) {
        let cycles = self.cycles.read(cx);
        let target = self.shown.as_ref().map(|shown| {
            let id = shown.spread.id;
            order_form::target(cycles.list(), cycles.is_creating(id), id)
        });
        if target != self.order_target {
            self.order_target = target;
            cx.notify();
        }
    }

    /// The spread's live value, rounded as its tag on the value axis: orders
    /// are usually placed near it. Before the history is shown there is no
    /// axis, and no level.
    fn live_level(&self, cx: &App) -> Option<Decimal> {
        let shown = self.shown.as_ref()?;
        let decimals = match &shown.history {
            History::Loaded {
                points, viewport, ..
            } => values_shown(points, viewport).map(tag_decimals)?,
            History::Loading | History::Failed => return None,
        };
        let live = self
            .live_spreads
            .read(cx)
            .spread(shown.spread.id)
            .and_then(|live| live.variables.get(SPREAD_VARIABLE).copied())?;
        Some(rounded(live, decimals))
    }

    /// A new cycle for the shown spread, or an order of the kind into its
    /// cycle. A new cycle starts with its entry, whatever the kind, and its
    /// direction from where the level is against the live value.
    fn open_at(
        &self,
        level: Option<Decimal>,
        kind: OrderKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(shown), Some(target)) = (&self.shown, self.order_target) else {
            return;
        };
        match target {
            Target::New => order_form::open_new_cycle(
                self.backend_api.clone(),
                self.cycles.clone(),
                shown.spread.clone(),
                level,
                direction_at(level, self.live_level(cx)),
                window,
                cx,
            ),
            Target::Existing(group) => order_form::open_order(
                self.backend_api.clone(),
                &self.cycles,
                group,
                kind,
                level,
                &shown.spread.name,
                window,
                cx,
            ),
            Target::Unavailable(_) => {}
        }
    }

    /// Live values of the shown spread only; the same one again sends nothing.
    fn watch(&self, spread_id: Option<Uuid>, cx: &mut Context<Self>) {
        self.live_spreads.update(cx, |live_spreads, cx| {
            live_spreads.watch(Watcher::Chart, spread_id.into_iter().collect(), cx)
        });
    }

    /// The live value updates the last bar or, past its end, opens a new one.
    /// Ignored until history is loaded: it reaches up to now, and the next
    /// event updates its last bar.
    fn live_spread_changed(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        let History::Loaded {
            points, viewport, ..
        } = &mut shown.history
        else {
            return;
        };
        let Some(live) = self.live_spreads.read(cx).spread(shown.spread.id) else {
            return;
        };
        let (Some(&value), Some(at)) = (live.variables.get(SPREAD_VARIABLE), live.values_at) else {
            return;
        };
        let (Some(bar), Some(last)) = (shown.timeframe.bar_start(at), points.last_mut()) else {
            return;
        };
        match bar.cmp(&last.timestamp) {
            Ordering::Less => return,
            Ordering::Equal if last.value == value => return,
            Ordering::Equal => last.value = value,
            Ordering::Greater => {
                points.push(ChartPoint {
                    label: local_time(bar, label_format(shown.timeframe)),
                    timestamp: bar,
                    value,
                });
                *viewport = viewport.appended(points.len());
            }
        }
        cx.notify();
    }

    fn load_history(&self, query: GetFormulaHistory, cx: &mut Context<Self>) -> Task<()> {
        let backend_api = self.backend_api.clone();
        cx.spawn(async move |chart, cx| {
            let result = backend_api.get_si_formula_history(&query).await;
            // Fails only when the panel is gone: nobody is left to show it to.
            let _ = chart.update(cx, |chart, cx| chart.history_loaded(result, cx));
        })
    }

    /// Always the answer of the current load: a new load replaces the task,
    /// and the old one's answer is dropped.
    fn history_loaded(&mut self, result: Result<FormulaHistory, SIError>, cx: &mut Context<Self>) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        let spread_id = shown.spread.id;
        shown.history = match result {
            Ok(history) => {
                let series = Series::from_history(history).unwrap_or_else(|| {
                    warn!(spread = %spread_id, "formula history has no spread series");
                    Series::default()
                });
                loaded(&series, label_format(shown.timeframe))
            }
            Err(error) => {
                warn!(spread = %spread_id, %error, "loading formula history failed");
                History::Failed
            }
        };
        cx.notify();
    }

    /// Fetches the points before the earliest loaded once the view nears it.
    /// Called after every move of the view.
    fn load_older_if_near(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        let History::Loaded {
            points,
            viewport,
            older,
            ..
        } = &mut shown.history
        else {
            return;
        };
        if *older != Older::Available || !viewport.is_near_start() {
            return;
        }
        let Some(earliest) = points.first().map(|point| point.timestamp) else {
            return;
        };
        let query = history_query(&shown.spread, shown.timeframe, earliest);
        *older = Older::Loading;
        let backend_api = self.backend_api.clone();
        shown._older_task = Some(cx.spawn(async move |chart, cx| {
            let result = backend_api.get_si_formula_history(&query).await;
            // Fails only when the panel is gone: nobody is left to show it to.
            let _ = chart.update(cx, |chart, cx| chart.older_loaded(result, cx));
        }));
    }

    /// Puts the older points in front, keeping the picture where it was. If the
    /// view is still near the start, the next move asks again.
    fn older_loaded(&mut self, result: Result<FormulaHistory, SIError>, cx: &mut Context<Self>) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        let spread_id = shown.spread.id;
        let format = label_format(shown.timeframe);
        let History::Loaded {
            points,
            viewport,
            older,
            first_loaded,
        } = &mut shown.history
        else {
            return;
        };
        let Some(earliest) = points.first().map(|point| point.timestamp) else {
            return;
        };
        *older = match result {
            Ok(history) => {
                let series = Series::from_history(history).unwrap_or_else(|| {
                    warn!(spread = %spread_id, "older formula history has no spread series");
                    Series::default()
                });
                let added = series.before(earliest);
                if added.is_empty() {
                    Older::Exhausted
                } else {
                    let mut merged = chart_points(added, format);
                    merged.append(points);
                    *points = merged;
                    *viewport = viewport.shifted(added.len());
                    *first_loaded += added.len();
                    Older::Available
                }
            }
            Err(error) => {
                warn!(spread = %spread_id, %error, "loading older formula history failed");
                Older::Failed
            }
        };
        cx.notify();
    }

    /// The loaded points, their viewport and how they were last drawn.
    fn plotted(&mut self) -> Option<(&[ChartPoint], &mut Viewport, PlotBounds)> {
        let bounds = self.plot_bounds.get()?;
        match &mut self.shown {
            Some(Shown {
                history:
                    History::Loaded {
                        points, viewport, ..
                    },
                ..
            }) => Some((points.as_slice(), viewport, bounds)),
            _ => None,
        }
    }

    fn left_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Taken by a button on the plot, the crosshair's «+».
        if window.default_prevented() {
            return;
        }
        let Some((points, viewport, bounds)) = self.plotted() else {
            return;
        };
        if bounds.is_over_value_axis(event.position) {
            if event.click_count >= 2 {
                *viewport = viewport.fit_values();
                cx.notify();
            }
            return;
        }
        if !bounds.is_over_area(event.position) {
            return;
        }
        if event.click_count >= 2 {
            *viewport = Viewport::reset(points.len());
            self.drag = None;
            self.load_older_if_near(cx);
        } else {
            self.drag = Some(Drag::Pan {
                last: event.position,
            });
        }
        cx.notify();
    }

    fn right_down(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some((_, _, bounds)) = self.plotted() else {
            return;
        };
        if bounds.is_over_area(event.position) {
            self.drag = Some(Drag::Frame {
                from: event.position,
                to: event.position,
            });
            cx.notify();
        }
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag else {
            return;
        };
        // Released where no handler saw it, such as outside the window.
        if event.pressed_button.is_none() {
            self.drag = None;
            cx.notify();
            return;
        }
        self.drag = match drag {
            Drag::Pan { last } => {
                if let Some((points, viewport, bounds)) = self.plotted() {
                    let area = bounds.area.size;
                    // The range seen before this move, fitted or the user's.
                    if let Some(values) = values_shown(points, viewport) {
                        let height = area.height.as_f32().max(1.);
                        let rise = (event.position.y - last.y).as_f32() / height;
                        if let Some(share) =
                            Decimal::from_f32(rise).filter(|share| !share.is_zero())
                        {
                            *viewport = viewport.pan_values(share, values);
                        }
                    }
                    let width = area.width.as_f32().max(1.);
                    let shift = f64::from((event.position.x - last.x).as_f32() / width);
                    *viewport = viewport.pan(-shift * viewport.span(), points.len());
                }
                self.load_older_if_near(cx);
                Some(Drag::Pan {
                    last: event.position,
                })
            }
            Drag::Frame { from, .. } => Some(Drag::Frame {
                from,
                to: event.position,
            }),
        };
        cx.notify();
    }

    /// Ends a drag; a frame zooms to what it showed, not to where the button
    /// was released: outside the panel the frame stops following the cursor.
    fn mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        if let Drag::Frame { from, to } = drag {
            self.zoom_to_frame(from, to);
            self.load_older_if_near(cx);
        }
        cx.notify();
    }

    /// A frame thinner than `MIN_FRAME` either way is a slip, not a zoom.
    fn zoom_to_frame(&mut self, from: Point<Pixels>, to: Point<Pixels>) {
        if (to.x - from.x).abs() < MIN_FRAME || (to.y - from.y).abs() < MIN_FRAME {
            return;
        }
        let Some((points, viewport, bounds)) = self.plotted() else {
            return;
        };
        let Some(values) = values_shown(points, viewport) else {
            return;
        };
        let scales = Scales::new(bounds.area.size, viewport, values);
        let area = bounds.area;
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
        if let (Some(top), Some(bottom)) = (top, bottom) {
            *viewport = viewport.zoom_to(
                (start, end),
                (top.min(bottom), top.max(bottom)),
                points.len(),
            );
        }
    }

    fn scroll(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let lines = wheel_lines(&event.delta);
        let Some((points, viewport, bounds)) = self.plotted() else {
            return;
        };
        if lines == 0. {
            return;
        }
        let Some(values) = values_shown(points, viewport) else {
            return;
        };
        let len = points.len();
        let scales = Scales::new(bounds.area.size, viewport, values);
        let local = event.position - bounds.area.origin;
        let factor = ZOOM_STEP.powf(-f64::from(lines));
        if bounds.is_over_value_axis(event.position) {
            if let (Some(anchor), Some(factor)) =
                (scales.value(local.y.as_f32()), Decimal::from_f64(factor))
            {
                *viewport = viewport.zoom_values(factor, anchor, values);
            }
        } else if bounds.is_over_area(event.position) {
            *viewport = if event.modifiers.shift {
                viewport.pan(f64::from(lines) * PAN_SHARE * viewport.span(), len)
            } else {
                let anchor = if event.modifiers.control {
                    scales.index(local.x.as_f32())
                } else {
                    viewport.end()
                };
                viewport.zoom_time(factor, anchor, len)
            };
            self.load_older_if_near(cx);
        } else {
            return;
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn plot(
        &self,
        points: &[ChartPoint],
        viewport: &Viewport,
        first_loaded: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let frame = match self.drag {
            Some(Drag::Frame { from, to }) => Some((from, to)),
            _ => None,
        };
        // No «+» when orders can go nowhere: the header button tells why.
        let order = self.order_target.and_then(|target| {
            let exits = match target {
                Target::New => false,
                Target::Existing(_) => true,
                Target::Unavailable(_) => return None,
            };
            Some(CrosshairOrder {
                on_click: Rc::new(cx.listener(
                    |chart, &(level, kind): &(Decimal, OrderKind), window, cx| {
                        chart.open_at(Some(level), kind, window, cx)
                    },
                )),
                exits,
            })
        });
        let plot = values_shown(points, viewport).map(|values| {
            Plot::new(
                points,
                *viewport,
                values,
                first_loaded,
                self.plot_bounds.clone(),
            )
            .frame(frame)
            .interactive(self.drag.is_none())
            .order(order)
        });
        div()
            .size_full()
            .p_2()
            .children(plot)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::left_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::right_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_mouse_up(MouseButton::Right, cx.listener(Self::mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_mouse_up_out(MouseButton::Right, cx.listener(Self::mouse_up))
            .on_scroll(cx.listener(Self::scroll))
            .into_any_element()
    }

    /// «+ Cycle» while the spread has none; «+ Order» with the menu of kinds
    /// for its cycle, disabled with the reason when orders can go nowhere.
    fn new_order_button(&self, spread: &Spread, cx: &Context<Self>) -> AnyElement {
        // Set together with the shown spread.
        let Some(target) = self.order_target else {
            return div().into_any_element();
        };
        let button = |id: &'static str, label: String, tooltip: String| {
            Button::new(id)
                .small()
                .icon(IconName::Plus)
                .label(label)
                .tooltip(tooltip)
        };
        match target {
            Target::New => button(
                "spread-chart-new-cycle",
                t!("SpreadChart.new_cycle").to_string(),
                t!("SpreadChart.new_cycle_tooltip").to_string(),
            )
            .on_click(cx.listener(|chart, _, window, cx| {
                chart.open_at(chart.live_level(cx), OrderKind::Open, window, cx)
            }))
            .into_any_element(),
            Target::Existing(group) => {
                let backend_api = self.backend_api.clone();
                let cycles = self.cycles.clone();
                let live = self.live_level(cx);
                let name = SharedString::from(spread.name.clone());
                button(
                    "spread-chart-new-order",
                    t!("SpreadChart.new_order").to_string(),
                    t!("SpreadChart.new_order_tooltip").to_string(),
                )
                .dropdown_menu(move |menu, _, _| {
                    order_form::kind_menu(menu, &backend_api, &cycles, group, live, None, &name)
                })
                .into_any_element()
            }
            Target::Unavailable(reason) => button(
                "spread-chart-new-order",
                t!("SpreadChart.new_order").to_string(),
                order_form::unavailable_text(reason),
            )
            .disabled(true)
            .into_any_element(),
        }
    }

    fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(shown) = &self.shown else {
            let text = match self.selected_spread.read(cx).selection() {
                Selection::None => t!("SpreadChart.select_spread"),
                Selection::Loading(_) | Selection::Loaded(_) => t!("SpreadChart.loading_spread"),
                Selection::Failed(_) => t!("SpreadChart.spread_failed"),
                Selection::Missing(_) => t!("SpreadChart.spread_missing"),
            };
            return div().child(text.to_string()).into_any_element();
        };
        let timeframes = Timeframe::ALL.into_iter().map(|timeframe| {
            Button::new(timeframe.element_id())
                .label(timeframe.short_label())
                .tooltip(timeframe.label())
                .selected(timeframe == shown.timeframe)
                .on_click(cx.listener(move |chart, _, _, cx| chart.set_timeframe(timeframe, cx)))
        });
        let go_to_current = Button::new("spread-chart-go-to-current")
            .ghost()
            .xsmall()
            .icon(IconName::ArrowRight)
            .tooltip(t!("SpreadChart.go_to_current").to_string())
            .disabled(!matches!(shown.history, History::Loaded { .. }))
            .on_click(cx.listener(|chart, _, _, cx| chart.go_to_current(cx)));
        let new_order = self.new_order_button(&shown.spread, cx);
        h_flex()
            .w_full()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(shown.spread.name.clone()),
            )
            .child(
                h_flex()
                    .flex_none()
                    .gap_1()
                    .child(
                        ButtonGroup::new("spread-chart-timeframes")
                            .ghost()
                            .xsmall()
                            .children(timeframes),
                    )
                    .child(go_to_current)
                    .child(new_order),
            )
            .into_any_element()
    }
}

fn label_format(timeframe: Timeframe) -> &'static str {
    match timeframe {
        Timeframe::Day => DAY_LABEL,
        _ => TIME_LABEL,
    }
}

fn loaded(series: &Series, label_format: &str) -> History {
    let points = chart_points(series.points(), label_format);
    History::Loaded {
        viewport: Viewport::reset(points.len()),
        points,
        older: Older::Available,
        first_loaded: 0,
    }
}

fn chart_points(points: &[SeriesPoint], label_format: &str) -> Vec<ChartPoint> {
    points
        .iter()
        .map(|point| ChartPoint {
            label: local_time(point.timestamp, label_format),
            timestamp: point.timestamp,
            value: point.value,
        })
        .collect()
}

/// The user's value range, or one fitted to the points between the edges.
fn values_shown(points: &[ChartPoint], viewport: &Viewport) -> Option<(Decimal, Decimal)> {
    viewport.values().or_else(|| {
        let inside = points.get(viewport.inside(points.len())?)?;
        value_range(inside.iter().map(|point| point.value))
    })
}

/// An entry below the live value buys the spread, one above it sells. At it,
/// or with no live value, the user picks.
fn direction_at(level: Option<Decimal>, live: Option<Decimal>) -> Option<TradeDirection> {
    match level?.cmp(&live?) {
        Ordering::Less => Some(TradeDirection::Buy),
        Ordering::Greater => Some(TradeDirection::Sell),
        Ordering::Equal => None,
    }
}

/// Wheel up is positive.
fn wheel_lines(delta: &ScrollDelta) -> f32 {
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

fn centered(child: impl IntoElement) -> AnyElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(child)
        .into_any_element()
}

impl Render for SpreadChart {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (danger, muted) = (theme.danger, theme.muted_foreground);
        let message =
            |text: String, color: Hsla| centered(div().text_sm().text_color(color).child(text));
        let body = match &self.shown {
            None => match self.selected_spread.read(cx).selection() {
                Selection::Loading(_) => centered(Spinner::new()),
                Selection::Failed(_) => {
                    message(t!("SpreadChart.spread_failed").to_string(), danger)
                }
                Selection::Missing(_) => {
                    message(t!("SpreadChart.spread_missing").to_string(), danger)
                }
                Selection::None | Selection::Loaded(_) => div().into_any_element(),
            },
            Some(Shown {
                history: History::Loading,
                ..
            }) => centered(Spinner::new()),
            Some(Shown {
                history: History::Failed,
                ..
            }) => message(t!("SpreadChart.history_failed").to_string(), danger),
            Some(Shown {
                history: History::Loaded { points, .. },
                ..
            }) if points.is_empty() => message(t!("SpreadChart.no_history").to_string(), muted),
            Some(Shown {
                history:
                    History::Loaded {
                        points,
                        viewport,
                        first_loaded,
                        ..
                    },
                ..
            }) => self.plot(points, viewport, *first_loaded, cx),
        };
        Frame::new(body).header(self.header(cx))
    }
}

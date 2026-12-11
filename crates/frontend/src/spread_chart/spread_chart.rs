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
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Selectable as _, Sizable as _,
        button::{Button, ButtonGroup, ButtonVariants as _},
        h_flex,
        menu::{DropdownMenu as _, PopupMenuItem},
        spinner::Spinner,
    },
    *,
};
use rust_decimal::Decimal;
use rust_i18n::t;
use tracing::warn;
use uuid::Uuid;

use super::{
    crosshair::CrosshairOrder,
    history::{History, Loaded},
    history_query::history_query,
    navigation::{self, Drag},
    orders::{CycleOrders, cycle_orders},
    plot::{Plot, tag_decimals},
    scales::{PlotBounds, SharedPlotBounds},
    series::{SPREAD_VARIABLE, Series},
    tags::rounded,
    timeframe::Timeframe,
    viewport::Viewport,
};
use crate::{
    BackendAPI,
    components::Frame,
    execution,
    models::{CycleList, Cycles, LiveSpreads, SelectedSpread, Selection, Watcher, selected_cycle},
    order_form::{self, OrderActions, Target},
};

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

/// The selected spread's `spread` series over its recent history.
pub(crate) struct SpreadChart {
    backend_api: BackendAPI,
    selected_spread: Entity<SelectedSpread>,
    live_spreads: Entity<LiveSpreads>,
    cycles: Entity<Cycles>,
    shown: Option<Shown>,
    /// Where «+ Order» sends the shown spread's orders; `None` with no spread.
    order_target: Option<Target>,
    /// `None` while the shown spread has no cycle.
    orders: Option<CycleOrders>,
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
        let cycles_changed = cx.observe(&cycles, |chart, _, cx| chart.update_orders(cx));
        let mut chart = Self {
            backend_api,
            selected_spread,
            live_spreads,
            cycles,
            shown: None,
            order_target: None,
            orders: None,
            drag: None,
            plot_bounds: SharedPlotBounds::default(),
            _selected_spread_changed: selected_spread_changed,
            _live_spreads_changed: live_spreads_changed,
            _cycles_changed: cycles_changed,
        };
        chart.show_selected_spread(cx);
        chart
    }

    /// A spread shown anew starts at its own timeframe; one still shown keeps
    /// its history and the user's timeframe. A refresh passes through no
    /// spread, so it starts anew.
    fn show_selected_spread(&mut self, cx: &mut Context<Self>) {
        let Some(spread) = self.selected_spread.read(cx).spread().cloned() else {
            self.shown = None;
            self.watch(None, cx);
            self.update_orders(cx);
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
        let Some(loaded) = self.loaded_mut() else {
            return;
        };
        loaded.viewport = loaded.viewport.to_latest(loaded.points().len());
        self.drag = None;
        cx.notify();
    }

    /// Loads the history afresh, up to now; the view resets when it arrives.
    fn show(&mut self, spread: Rc<Spread>, timeframe: Timeframe, cx: &mut Context<Self>) {
        let query = history_query(&spread, timeframe, Utc::now());
        let history_task =
            request_history(self.backend_api.clone(), query, Self::history_loaded, cx);
        self.watch(Some(spread.id), cx);
        self.shown = Some(Shown {
            spread,
            timeframe,
            history: History::Loading,
            _history_task: history_task,
            _older_task: None,
        });
        self.drag = None;
        self.update_orders(cx);
        cx.notify();
    }

    /// Where new orders go and the cycle's live ones. Kept, not worked out in
    /// render: the chart redraws only when they change, not on every cycle
    /// update.
    fn update_orders(&mut self, cx: &mut Context<Self>) {
        let cycles = self.cycles.read(cx);
        let spread_id = self.shown.as_ref().map(|shown| shown.spread.id);
        let target =
            spread_id.map(|id| order_form::target(cycles.list(), cycles.is_creating(id), id));
        let orders = match cycles.list() {
            CycleList::Loaded(list) => selected_cycle(list, spread_id).map(|cycle| {
                cycle_orders(cycle, |order_id| {
                    cycles.is_deleting(cycle.id) || cycles.is_deleting_order(order_id)
                })
            }),
            CycleList::Loading | CycleList::Failed => None,
        };
        if target != self.order_target || orders != self.orders {
            self.order_target = target;
            self.orders = orders;
            cx.notify();
        }
    }

    /// The spread's live value, rounded as its tag on the value axis: orders
    /// are usually placed near it. Before the history is shown there is no
    /// axis, and no level.
    fn live_level(&self, cx: &App) -> Option<Decimal> {
        let shown = self.shown.as_ref()?;
        let decimals = match &shown.history {
            History::Loaded(loaded) => loaded.values_shown().map(tag_decimals)?,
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

    /// Ignored until history is loaded: it reaches up to now, and the next
    /// event updates its last bar.
    fn live_spread_changed(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        let History::Loaded(loaded) = &mut shown.history else {
            return;
        };
        let Some(live) = self.live_spreads.read(cx).spread(shown.spread.id) else {
            return;
        };
        let (Some(&value), Some(at)) = (live.variables.get(SPREAD_VARIABLE), live.values_at) else {
            return;
        };
        if loaded.apply_live(value, at, shown.timeframe) {
            cx.notify();
        }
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
                History::Loaded(Loaded::new(&series, shown.timeframe))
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
        let History::Loaded(loaded) = &mut shown.history else {
            return;
        };
        let Some(earliest) = loaded.start_older_load() else {
            return;
        };
        let query = history_query(&shown.spread, shown.timeframe, earliest);
        shown._older_task = Some(request_history(
            self.backend_api.clone(),
            query,
            Self::older_loaded,
            cx,
        ));
    }

    fn older_loaded(&mut self, result: Result<FormulaHistory, SIError>, cx: &mut Context<Self>) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        let spread_id = shown.spread.id;
        let History::Loaded(loaded) = &mut shown.history else {
            return;
        };
        match result {
            Ok(history) => {
                let series = Series::from_history(history).unwrap_or_else(|| {
                    warn!(spread = %spread_id, "older formula history has no spread series");
                    Series::default()
                });
                loaded.prepend_older(&series, shown.timeframe);
            }
            Err(error) => {
                warn!(spread = %spread_id, %error, "loading older formula history failed");
                loaded.older_failed();
            }
        }
        cx.notify();
    }

    fn loaded_mut(&mut self) -> Option<&mut Loaded> {
        match &mut self.shown.as_mut()?.history {
            History::Loaded(loaded) => Some(loaded),
            History::Loading | History::Failed => None,
        }
    }

    /// The loaded history and where the last frame drew it.
    fn plotted(&mut self) -> Option<(&mut Loaded, PlotBounds)> {
        let bounds = self.plot_bounds.get()?;
        Some((self.loaded_mut()?, bounds))
    }

    fn left_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Taken by a button on the plot: the crosshair's «+», an order badge.
        if window.default_prevented() {
            return;
        }
        let Some((loaded, bounds)) = self.plotted() else {
            return;
        };
        if bounds.is_over_value_axis(event.position) {
            if event.click_count >= 2 {
                loaded.viewport = loaded.viewport.fit_values();
                cx.notify();
            }
            return;
        }
        if !bounds.is_over_area(event.position) {
            return;
        }
        if event.click_count >= 2 {
            loaded.viewport = Viewport::reset(loaded.points().len());
            self.drag = None;
            self.load_older_if_near(cx);
        } else {
            self.drag = Some(Drag::Pan {
                last: event.position,
            });
        }
        cx.notify();
    }

    fn right_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Taken by a button on the plot.
        if window.default_prevented() {
            return;
        }
        let Some((_, bounds)) = self.plotted() else {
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
                if let Some((loaded, bounds)) = self.plotted() {
                    loaded.viewport = navigation::panned(
                        loaded.viewport,
                        loaded.values_shown(),
                        loaded.points().len(),
                        bounds.area.size,
                        last,
                        event.position,
                    );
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

    fn zoom_to_frame(&mut self, from: Point<Pixels>, to: Point<Pixels>) {
        let Some((loaded, bounds)) = self.plotted() else {
            return;
        };
        let Some(values) = loaded.values_shown() else {
            return;
        };
        let len = loaded.points().len();
        if let Some(viewport) =
            navigation::framed(loaded.viewport, values, len, bounds.area, from, to)
        {
            loaded.viewport = viewport;
        }
    }

    fn scroll(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let lines = navigation::wheel_lines(&event.delta);
        if lines == 0. {
            return;
        }
        let Some((loaded, bounds)) = self.plotted() else {
            return;
        };
        let Some(values) = loaded.values_shown() else {
            return;
        };
        let (viewport, len) = (loaded.viewport, loaded.points().len());
        if bounds.is_over_value_axis(event.position) {
            loaded.viewport =
                navigation::values_zoomed(viewport, values, bounds.area, lines, event.position);
        } else if bounds.is_over_area(event.position) {
            loaded.viewport =
                navigation::time_scrolled(viewport, values, len, bounds.area, lines, event);
            self.load_older_if_near(cx);
        } else {
            return;
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn plot(&self, loaded: &Loaded, cx: &mut Context<Self>) -> AnyElement {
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
        let plot = loaded.values_shown().map(|values| {
            Plot::new(
                loaded.points(),
                loaded.viewport,
                values,
                loaded.first_loaded(),
                self.plot_bounds.clone(),
            )
            .frame(frame)
            .interactive(self.drag.is_none())
            .order(order)
            .orders(self.orders.as_ref().map(|orders| {
                let actions = OrderActions {
                    backend_api: self.backend_api.clone(),
                    cycles: self.cycles.clone(),
                    cycle_name: orders.cycle_name.clone().into(),
                };
                (orders, actions)
            }))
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

    /// «⋯» beside the spread's name. While the spread reloads the header shows
    /// no spread, so the button has no busy state of its own.
    fn spread_actions(&self, spread: &Rc<Spread>) -> AnyElement {
        let label = t!("SpreadChart.spread_actions").to_string();
        let (spread, cycles) = (spread.clone(), self.cycles.clone());
        let selected_spread = self.selected_spread.clone();
        Button::new("spread-chart-spread-actions")
            .outline()
            .small()
            .icon(IconName::Ellipsis)
            .accessibility_label(label.clone())
            .tooltip(label)
            .dropdown_menu(move |menu, _, _| {
                let (spread, cycles) = (spread.clone(), cycles.clone());
                let selected_spread = selected_spread.clone();
                menu.item(
                    PopupMenuItem::new(t!("Execution.open").to_string())
                        .icon(IconName::SlidersHorizontal)
                        .on_click(move |_, window, cx| {
                            execution::open(&spread, &cycles, window, cx)
                        }),
                )
                .item(
                    PopupMenuItem::new(t!("SpreadChart.refresh_spread").to_string())
                        .icon(IconName::RefreshCw)
                        .on_click(move |_, _, cx| {
                            selected_spread
                                .update(cx, |selected_spread, cx| selected_spread.reload(cx))
                        }),
                )
            })
            .into_any_element()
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
            .disabled(!matches!(shown.history, History::Loaded(_)))
            .on_click(cx.listener(|chart, _, _, cx| chart.go_to_current(cx)));
        let new_order = self.new_order_button(&shown.spread, cx);
        let spread_actions = self.spread_actions(&shown.spread);
        h_flex()
            .w_full()
            .justify_between()
            .gap_2()
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(div().min_w_0().truncate().child(shown.spread.name.clone()))
                    .child(spread_actions),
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

/// The answer goes to `answered`, unless the panel is gone by then.
fn request_history(
    backend_api: BackendAPI,
    query: GetFormulaHistory,
    answered: fn(&mut SpreadChart, Result<FormulaHistory, SIError>, &mut Context<SpreadChart>),
    cx: &mut Context<SpreadChart>,
) -> Task<()> {
    cx.spawn(async move |chart, cx| {
        let result = backend_api.get_si_formula_history(&query).await;
        // Fails only when the panel is gone: nobody is left to show it to.
        let _ = chart.update(cx, |chart, cx| answered(chart, result, cx));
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
        let body = match self.shown.as_ref().map(|shown| &shown.history) {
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
            Some(History::Loading) => centered(Spinner::new()),
            Some(History::Failed) => message(t!("SpreadChart.history_failed").to_string(), danger),
            Some(History::Loaded(loaded)) if loaded.points().is_empty() => {
                message(t!("SpreadChart.no_history").to_string(), muted)
            }
            Some(History::Loaded(loaded)) => self.plot(loaded, cx),
        };
        Frame::new(body).header(self.header(cx))
    }
}

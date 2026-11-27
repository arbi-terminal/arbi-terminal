use std::{
    cell::Cell,
    collections::{BTreeMap, HashMap},
    ops::{Bound, RangeInclusive},
    rc::Rc,
    time::Duration,
};

use backend::api::{CycleStatus, OrderKind, service::results::Cycle};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{InputEvent, InputState, NumberInputEvent},
        menu::{ContextMenuExt as _, DropdownMenu as _, PopupMenuItem},
        spinner::Spinner,
        tag::Tag,
        tooltip::Tooltip,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_decimal::{
    Decimal,
    prelude::{FromPrimitive as _, ToPrimitive as _},
};
use rust_i18n::t;
use uuid::Uuid;

use super::{
    book::{BookError, BookSide, SyntheticBook, format_price, synthetic_book},
    compression::{self, CompressionEvent, CompressionPicker},
    ladder::{HALF_ROWS, Ladder},
    orders::{RowOrder, RowOrders, row_orders},
    ruler::Ruler,
    status::{ruler_row, status_row},
};
use crate::{
    BackendAPI,
    components::Frame,
    models::{CycleList, Cycles, SelectedSpread, cycle_label, selected_cycle},
    order_form::{self, EditableOrder, Locked, Target},
    persistence,
};

const ROW_HEIGHT: Rems = rems(1.25);
/// The ruler row keeps to the ladder's columns.
pub(super) const ORDERS_WIDTH: Rems = rems(5.);
/// Ladder rows per line of a mouse wheel. A touchpad scrolls in pixels and
/// does not use it.
const ROWS_PER_LINE: Decimal = Decimal::from_parts(3, 0, 0, false, 0);
/// Holding a key steps many times a second; only the last factor is written.
/// A save still waiting when the app closes is lost.
const SAVE_DELAY: Duration = Duration::from_millis(300);
const BAR_OPACITY: f32 = 0.2;
const ORDERS_ROW_OPACITY: f32 = 0.1;
/// Fainter than a row with orders: those keep their own fill.
const MEASURED_ROW_OPACITY: f32 = 0.08;

/// What stands in the panel instead of a ladder.
#[derive(Clone, Copy)]
enum Message {
    SelectSpread,
    CyclesFailed,
    /// The spread has no unfinished cycle, or several.
    NoCycle,
    NotReady,
    Stopped,
    /// A leg has no two-sided quotes, or too few for one whole synthetic lot.
    NotEnoughQuotes,
}

enum Content {
    Loading,
    Message(Message),
    Failed(BookError),
    Book {
        book: SyntheticBook,
        /// By row price, on the book's grid.
        orders: BTreeMap<Decimal, RowOrders>,
        /// For the title of an order's edit form.
        cycle_name: SharedString,
    },
}

/// The cycle whose book is shown.
struct ShownCycle {
    id: Uuid,
    name: SharedString,
}

/// The DOM panel: the order book of the selected spread. It needs the
/// spread's cycle, because the backend sends the order books of the legs only
/// with a cycle; without one there is nothing to show.
pub(crate) struct SyntheticDom {
    backend_api: BackendAPI,
    selected_spread: Entity<SelectedSpread>,
    cycles: Entity<Cycles>,
    cycle: Option<ShownCycle>,
    content: Content,
    ladder: Ladder,
    ruler: Ruler,
    /// The row under the pointer, by its place on screen.
    hovered_row: Option<usize>,
    /// The ladder's height at the last layout: which rows are seen.
    ladder_height: Rc<Cell<Pixels>>,
    /// The display step is the base tick times this.
    compression: u32,
    is_compression_open: bool,
    /// Typed text counts on Enter only; opening the picker shows the factor.
    compression_input: Entity<InputState>,
    /// Factors already known this run, by cycle: a cycle seen again shows
    /// its factor at once.
    compressions: HashMap<Uuid, u32>,
    /// Reads the shown cycle's saved factor; the ladder waits for it.
    compression_load: Option<Task<()>>,
    /// A save waiting out `SAVE_DELAY`, with its cycle: another choice for
    /// that cycle replaces it, so only the last one is written.
    compression_save: Option<(Uuid, Task<()>)>,
    /// Where a click on a row sends orders; `None` until the spread is
    /// loaded. Kept, as the chart's, rather than worked out per row.
    order_target: Option<Target>,
    _selected_spread_changed: Subscription,
    _cycles_changed: Subscription,
    _compression_steps: Subscription,
    _compression_typed: Subscription,
}

impl SyntheticDom {
    pub(crate) fn new(
        backend_api: BackendAPI,
        selected_spread: Entity<SelectedSpread>,
        cycles: Entity<Cycles>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let selected_spread_changed = cx.observe(&selected_spread, |dom, _, cx| dom.rebuild(cx));
        let cycles_changed = cx.observe(&cycles, |dom, _, cx| dom.rebuild(cx));
        // Without the kit's own step −/+ come as events: the factor is ours.
        let compression_input = cx.new(|cx| {
            let mut input = InputState::new(window, cx);
            input.set_step(None, window, cx);
            input
        });
        let compression_steps = cx.subscribe_in(
            &compression_input,
            window,
            |dom, _, NumberInputEvent::Step(action): &NumberInputEvent, window, cx| {
                dom.choose_compression(compression::stepped(dom.compression, *action), cx);
                dom.show_compression(window, cx);
            },
        );
        let compression_typed = cx.subscribe_in(
            &compression_input,
            window,
            |dom, input, event: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    match compression::parse(&input.read(cx).value()) {
                        Some(compression) => {
                            dom.choose_compression(compression, cx);
                            dom.is_compression_open = false;
                            cx.notify();
                        }
                        None => dom.show_compression(window, cx),
                    }
                }
            },
        );
        let mut dom = Self {
            backend_api,
            selected_spread,
            cycles,
            cycle: None,
            content: Content::Loading,
            ladder: Ladder::default(),
            ruler: Ruler::default(),
            hovered_row: None,
            ladder_height: Rc::default(),
            compression: compression::MIN,
            is_compression_open: false,
            compression_input,
            compressions: HashMap::new(),
            compression_load: None,
            compression_save: None,
            order_target: None,
            _selected_spread_changed: selected_spread_changed,
            _cycles_changed: cycles_changed,
            _compression_steps: compression_steps,
            _compression_typed: compression_typed,
        };
        dom.rebuild(cx);
        dom
    }

    /// Rebuilds the book on every change of the cycles, others' too: a
    /// few times a second, and cheap. Another cycle starts a new grid at
    /// its own factor: known this run, else saved, else 1. While the saved
    /// one is read, a spinner stands in for the ladder.
    fn rebuild(&mut self, cx: &mut Context<Self>) {
        let selected_spread = self.selected_spread.read(cx);
        let spread_id = selected_spread.id();
        let loaded_spread_id = selected_spread.spread().map(|spread| spread.id);
        let cycles = self.cycles.read(cx);
        self.order_target = loaded_spread_id
            .map(|id| order_form::target(cycles.list(), cycles.is_creating(id), id));
        let shown = match cycles.list() {
            CycleList::Loading => Err(Content::Loading),
            CycleList::Failed => Err(Content::Message(Message::CyclesFailed)),
            CycleList::Loaded(list) => match selected_cycle(list, spread_id) {
                None if spread_id.is_none() => Err(Content::Message(Message::SelectSpread)),
                None => Err(Content::Message(Message::NoCycle)),
                Some(cycle) => Ok(cycle),
            },
        };
        let shown_id = shown.as_ref().ok().map(|cycle| cycle.id);
        let cycle_changed = shown_id != self.cycle.as_ref().map(|cycle| cycle.id);
        let mut must_read = false;
        if cycle_changed {
            self.ladder.reset();
            self.is_compression_open = false;
            let known = shown_id.and_then(|id| self.compressions.get(&id).copied());
            must_read = shown_id.is_some() && known.is_none();
            self.compression = known.unwrap_or(compression::MIN);
        }
        let reading = if cycle_changed {
            must_read
        } else {
            self.compression_load.is_some()
        };
        let (cycle, mut content) = match shown {
            Err(content) => (None, content),
            Ok(cycle) => (
                Some(ShownCycle {
                    id: cycle.id,
                    name: cycle_label(cycle).into(),
                }),
                if reading {
                    Content::Loading
                } else {
                    cycle_content(cycle, self.compression)
                },
            ),
        };
        let mut new_grid = false;
        if let Content::Book { book, .. } = &content {
            new_grid = self.ladder.rebuilt(book);
            if !self.ladder.has_grid() {
                content = Content::Failed(BookError::Calculation);
            }
        }
        self.cycle = cycle;
        self.content = content;
        // Another cycle, factor or market step: the old pick was on rows
        // that are gone. Without a ladder no «left» comes, so the pointer
        // is forgotten too; a ladder back under a still pointer reports
        // its row again when painted.
        if !matches!(self.content, Content::Book { .. }) {
            self.hovered_row = None;
            self.ruler.clear();
        } else if new_grid {
            self.ruler.clear();
            self.repick();
        }
        if cycle_changed {
            // Another cycle, or none, drops a read for the one before.
            self.compression_load = shown_id
                .filter(|_| must_read)
                .map(|id| self.read_compression(id, cx));
        }
        cx.notify();
    }

    /// The saved factor, or 1 when there is none or it cannot be read;
    /// either way the cycle's factor is known for the rest of the run.
    fn read_compression(&self, cycle_id: Uuid, cx: &mut Context<Self>) -> Task<()> {
        let backend_api = self.backend_api.clone();
        cx.spawn(async move |dom, cx| {
            let saved: Option<u32> =
                persistence::load(&backend_api, &compression::key(cycle_id)).await;
            let compression = saved
                .and_then(compression::in_range)
                .unwrap_or(compression::MIN);
            // Fails only when the panel is gone.
            let _ = dom.update(cx, |dom, cx| {
                dom.compressions.insert(cycle_id, compression);
                if dom.cycle.as_ref().map(|cycle| cycle.id) == Some(cycle_id) {
                    dom.compression = compression;
                    dom.compression_load = None;
                    dom.rebuild(cx);
                }
            });
        })
    }

    /// The user's choice, kept for the cycle: at once for this run, in
    /// storage after `SAVE_DELAY` without another choice.
    fn choose_compression(&mut self, compression: u32, cx: &mut Context<Self>) {
        let Some(cycle_id) = self.cycle.as_ref().map(|cycle| cycle.id) else {
            return;
        };
        if compression == self.compression {
            return;
        }
        self.compressions.insert(cycle_id, compression);
        self.compression = compression;
        self.ladder.reset();
        self.rebuild(cx);
        // A save for another cycle still waits: it finishes on its own.
        if let Some((saving_id, save)) = self.compression_save.take()
            && saving_id != cycle_id
        {
            save.detach();
        }
        let backend_api = self.backend_api.clone();
        let key = compression::key(cycle_id);
        let save = cx.spawn(async move |_, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            persistence::save(&backend_api, &key, &compression).await;
        });
        self.compression_save = Some((cycle_id, save));
    }

    /// The field shows the factor in use, not what was typed.
    fn show_compression(&self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.compression.to_string();
        self.compression_input
            .update(cx, |input, cx| input.set_value(text, window, cx));
    }

    fn compression_event(
        &mut self,
        event: &CompressionEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            CompressionEvent::OpenChanged(open) => {
                self.is_compression_open = *open;
                if *open {
                    self.show_compression(window, cx);
                    // Typing replaces the factor at once.
                    self.compression_input
                        .update(cx, |input, cx| input.select_all(window, cx));
                }
            }
            CompressionEvent::Chosen(compression) => {
                self.is_compression_open = false;
                self.choose_compression(*compression, cx);
            }
        }
        cx.notify();
    }

    /// Puts the best prices back in the middle, with the same step. The row
    /// under the pointer now has another price, so the ruler starts over
    /// from it.
    fn recenter(&mut self, cx: &mut Context<Self>) {
        let Content::Book { book, .. } = &self.content else {
            return;
        };
        self.ladder.recenter(book);
        self.ruler.clear();
        self.repick();
        cx.notify();
    }

    /// The pointer came onto the row at `position`.
    fn row_hovered(&mut self, position: usize, cx: &mut Context<Self>) {
        self.hovered_row = Some(position);
        if self.repick() {
            cx.notify();
        }
    }

    /// The pointer left the ladder.
    fn ladder_left(&mut self, cx: &mut Context<Self>) {
        self.hovered_row = None;
        if self.ruler.clear() {
            cx.notify();
        }
    }

    /// The ruler measures to the row under the pointer at its current
    /// price: rows keep their place under a still pointer while the grid
    /// moves (wheel, recentring, a new grid). `true` if the pick changed.
    fn repick(&mut self) -> bool {
        let (Some(position), Content::Book { book, .. }) = (self.hovered_row, &self.content) else {
            return false;
        };
        let Some(price) = self.ladder.position_price(position) else {
            return false;
        };
        self.ruler.hovered(price, book)
    }

    /// The cycle's name, recentring and compression; the picker is
    /// disabled until the factor is known.
    fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(cycle) = &self.cycle else {
            return div()
                .truncate()
                .child(t!("Panels.dom").to_string())
                .into_any_element();
        };
        let tooltip = cycle.name.clone();
        let name = div()
            .id("dom-cycle-name")
            .flex_1()
            .min_w_0()
            .truncate()
            .child(cycle.name.clone())
            .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx));
        let picker = CompressionPicker {
            compression: self.compression,
            is_open: self.is_compression_open,
            disabled: self.compression_load.is_some(),
            input: self.compression_input.clone(),
            on_event: Rc::new(cx.listener(|dom, event: &CompressionEvent, window, cx| {
                dom.compression_event(event, window, cx)
            })),
        };
        let recenter = Button::new("dom-recenter")
            .ghost()
            .xsmall()
            .icon(IconName::LocateFixed)
            .accessibility_label(t!("SyntheticDom.recenter").to_string())
            .tooltip(t!("SyntheticDom.recenter_hint").to_string())
            .disabled(!matches!(self.content, Content::Book { .. }))
            .on_click(cx.listener(|dom, _, _, cx| dom.recenter(cx)));
        h_flex()
            .w_full()
            .justify_between()
            .gap_2()
            .child(name)
            .child(h_flex().flex_none().gap_1().child(recenter).child(picker))
            .into_any_element()
    }

    /// Rows take clicks only when the form can open: it needs the loaded
    /// spread and a place for the orders.
    fn takes_orders(&self) -> bool {
        matches!(self.order_target, Some(Target::New | Target::Existing(_)))
    }

    /// An entry at the row's price. Rows show only with a cycle, so a new
    /// cycle is opened only if the list changed under the click.
    fn new_order(&mut self, price: Decimal, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(spread), Some(target)) = (
            self.selected_spread.read(cx).spread().cloned(),
            self.order_target,
        ) else {
            return;
        };
        match target {
            Target::New => order_form::open_new_cycle(
                self.backend_api.clone(),
                self.cycles.clone(),
                spread,
                Some(price),
                None,
                window,
                cx,
            ),
            Target::Existing(group) => order_form::open_order(
                self.backend_api.clone(),
                &self.cycles,
                group,
                OrderKind::Open,
                Some(price),
                &spread.name,
                window,
                cx,
            ),
            Target::Unavailable(_) => {}
        }
    }

    /// Wheel up shows higher prices.
    fn scroll(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Content::Book { book, .. } = &self.content else {
            return;
        };
        let rows = match &event.delta {
            ScrollDelta::Lines(lines) => {
                Decimal::from_f32(lines.y).and_then(|lines| lines.checked_mul(ROWS_PER_LINE))
            }
            ScrollDelta::Pixels(pixels) => {
                let row_height = ROW_HEIGHT.to_pixels(window.rem_size()).as_f32();
                Decimal::from_f32(pixels.y.as_f32() / row_height)
            }
        };
        let Some(rows) = rows.filter(|rows| !rows.is_zero()) else {
            return;
        };
        self.ladder.scroll_by(rows, book);
        self.repick();
        cx.stop_propagation();
        cx.notify();
    }

    /// The rows seen each way from the centre row, which sits in the middle
    /// of the panel, and a half-seen row at each edge; all `HALF_ROWS` until
    /// the panel is measured. A row keeps its position counted from
    /// `HALF_ROWS` rows above the centre. A price that overflows leaves its
    /// row empty, so the centre stays in the middle.
    fn ladder_rows(
        &self,
        book: &SyntheticBook,
        orders: &BTreeMap<Decimal, RowOrders>,
        cycle_name: &SharedString,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let row_height = ROW_HEIGHT.to_pixels(window.rem_size());
        let visible = visible_half(self.ladder_height.get(), row_height);
        let drawn = visible.saturating_add(1).min(HALF_ROWS);
        let rows: Vec<(usize, Option<Row>)> = (-drawn..=drawn)
            .rev()
            .filter_map(|row| {
                let position = usize::try_from(HALF_ROWS.checked_sub(row)?).ok()?;
                let content = self.ladder.row_price(row).map(|price| Row {
                    price,
                    ask: book.lots(BookSide::Ask, price),
                    bid: book.lots(BookSide::Bid, price),
                    orders: orders.get(&price),
                });
                Some((position, content))
            })
            .collect();
        let is_visible = |position: usize| {
            i64::try_from(position).is_ok_and(|position| (HALF_ROWS - position).abs() <= visible)
        };
        let step = book.display_step();
        let top = self.ladder.row_price(visible);
        let bottom = self.ladder.row_price(-visible);
        let above = top.and_then(|top| {
            let beyond = orders.range((Bound::Excluded(top), Bound::Unbounded));
            edge_marker("dom-orders-above", "↑", beyond.rev(), step, cx)
        });
        // Both lists read top to bottom, as the ladder does.
        let below = bottom.and_then(|bottom| {
            edge_marker(
                "dom-orders-below",
                "↓",
                orders.range(..bottom).rev(),
                step,
                cx,
            )
        });
        let level = self.ruler.level(book);
        let measured = level.and_then(|(side, price)| {
            let best = book.best(side)?;
            Some(match side {
                BookSide::Ask => (side, best..=price),
                BookSide::Bid => (side, price..=best),
            })
        });
        let look = Look {
            measured,
            most: rows
                .iter()
                .filter(|(position, _)| is_visible(*position))
                .filter_map(|(_, row)| row.as_ref()?.lots())
                .max()
                .unwrap_or(Decimal::ZERO),
            best: [book.best(BookSide::Ask), book.best(BookSide::Bid)],
            clickable: self.takes_orders(),
            step,
            cycle_name: cycle_name.clone(),
        };
        let to_centre = row_height.as_f32() * (drawn as f32 + 0.5);
        // Measured after layout; a new height draws again once this frame
        // is done (no view can be invalidated while drawing).
        let height = self.ladder_height.clone();
        let dom_id = cx.entity_id();
        let measure = canvas(
            move |bounds, window, cx| {
                if height.get() != bounds.size.height {
                    height.set(bounds.size.height);
                    window.defer(cx, move |_, cx| cx.notify(dom_id));
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        let rows: Vec<AnyElement> = rows
            .into_iter()
            .map(|(position, row)| match row {
                Some(row) => self.row(position, row, &look, cx),
                None => div().h(ROW_HEIGHT).into_any_element(),
            })
            .collect();
        v_flex()
            .size_full()
            .child(status_row(book, cx))
            .child(column_heads(above, cx))
            .child(
                div()
                    .id("dom-ladder")
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .overflow_hidden()
                    .on_scroll(cx.listener(Self::scroll))
                    .on_mouse_down(
                        MouseButton::Middle,
                        cx.listener(|dom, _, _, cx| dom.recenter(cx)),
                    )
                    .on_hover(cx.listener(|dom, hovered: &bool, _, cx| {
                        if !hovered {
                            dom.ladder_left(cx);
                        }
                    }))
                    .child(measure)
                    .child(
                        v_flex()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(relative(0.5))
                            .mt(px(-to_centre))
                            .children(rows),
                    ),
            )
            .child(ruler_row(book, level, below, cx))
            .into_any_element()
    }

    /// `position` only tells the rows apart for their click state.
    fn row(
        &self,
        position: usize,
        row: Row<'_>,
        look: &Look,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let orders = row
            .orders
            .and_then(|orders| self.orders_cell(row.price, orders, look, cx));
        let theme = cx.theme();
        let (best_fill, hover_fill, muted, info) = (
            theme.secondary,
            theme.table_hover,
            theme.muted_foreground,
            theme.info,
        );
        let side_color = match (row.ask, row.bid) {
            (Some(_), _) => Some(theme.danger),
            (None, Some(_)) => Some(theme.success),
            (None, None) => None,
        };
        let is_best = look.best.contains(&Some(row.price));
        let measured_fill = look
            .measured
            .as_ref()
            .filter(|(_, rows)| rows.contains(&row.price))
            .map(|(side, _)| match side {
                BookSide::Ask => theme.danger,
                BookSide::Bid => theme.success,
            });
        let share = match (row.lots(), look.most.is_zero()) {
            (Some(lots), false) => lots
                .checked_div(look.most)
                .and_then(|share| share.to_f32())
                // A half-seen edge row may hold more than `most`.
                .map_or(0., |share| share.min(1.)),
            _ => 0.,
        };
        let volume = match (row.ask, row.bid) {
            (Some(ask), Some(bid)) => format!("{} / {}", ask.normalize(), bid.normalize()),
            (Some(lots), None) | (None, Some(lots)) => lots.normalize().to_string(),
            (None, None) => String::new(),
        };
        let bar = side_color.map(|color| {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(relative(share))
                .bg(color.opacity(BAR_OPACITY))
        });
        let price = row.price;
        let row = h_flex()
            .id(("dom-row", position))
            .h(ROW_HEIGHT)
            .px_2()
            .gap_2()
            .text_sm()
            .when_some(measured_fill, |this, color| {
                this.bg(color.opacity(MEASURED_ROW_OPACITY))
            })
            .when(orders.is_some(), |this| {
                this.bg(info.opacity(ORDERS_ROW_OPACITY))
            })
            .on_hover(cx.listener(move |dom, hovered: &bool, _, cx| {
                if *hovered {
                    dom.row_hovered(position, cx);
                }
            }))
            .when(is_best, |this| {
                this.bg(best_fill).font_weight(FontWeight::SEMIBOLD)
            })
            .hover(|this| this.bg(hover_fill))
            .child(
                h_flex()
                    .flex_1()
                    .h_full()
                    .relative()
                    .justify_end()
                    .children(bar)
                    .child(div().relative().child(volume)),
            )
            .child(
                div()
                    .flex_1()
                    .text_right()
                    .text_color(side_color.unwrap_or(muted))
                    .child(format_price(price, look.step)),
            )
            .child(
                h_flex()
                    .id(("dom-orders-cell", position))
                    .flex_none()
                    .w(ORDERS_WIDTH)
                    .justify_end()
                    .overflow_hidden()
                    // The whole cell, not only the button: a near miss
                    // would open a new order.
                    .when(orders.is_some(), |this| {
                        this.on_click(|_, _, cx| cx.stop_propagation())
                    })
                    .children(orders),
            )
            .when(look.clickable, |this| {
                this.cursor_pointer().on_click(
                    cx.listener(move |dom, _, window, cx| dom.new_order(price, window, cx)),
                )
            });
        // The menu of kinds, at the row's price for every kind: it was picked.
        let Some(Target::Existing(group)) = self.order_target else {
            return row.into_any_element();
        };
        let backend_api = self.backend_api.clone();
        let cycles = self.cycles.clone();
        let name = look.cycle_name.clone();
        row.context_menu(move |menu, _, _| {
            order_form::kind_menu(
                menu,
                &backend_api,
                &cycles,
                group,
                Some(price),
                Some(price),
                &name,
            )
        })
        .into_any_element()
    }

    /// The first kind with its lots and «+N» for the rest: several kinds do
    /// not fit, and none is cut off unseen; lots too long for the cell end
    /// in «…». One order opens its edit form, several a menu of them.
    /// Keyed by price inside a row keyed by position: a scroll changes the
    /// pair, so an open menu closes rather than stay over other orders.
    fn orders_cell(
        &self,
        price: Decimal,
        orders: &RowOrders,
        look: &Look,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let mut kinds = orders.kinds();
        let (kind, lots) = kinds.next()?;
        let more = kinds.count();
        let id = SharedString::from(format!("dom-orders-{}", price.normalize()));
        let button = Button::new(id)
            .ghost()
            .xsmall()
            .min_w_0()
            // Kit buttons never shrink; this one gives way so its lots
            // can end in «…».
            .flex_shrink(1.)
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(cx.theme().info)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(lots.normalize().to_string()),
            )
            .child(kind_tag(kind).flex_none())
            .when(more > 0, |this| {
                this.child(
                    Tag::secondary()
                        .outline()
                        .small()
                        .flex_none()
                        .child(format!("+{more}")),
                )
            });
        Some(match orders.orders() {
            [order] => self.one_order(button, order, look),
            several => self.order_menu(button, several, look),
        })
    }

    fn one_order(&self, button: Button, order: &RowOrder, look: &Look) -> AnyElement {
        let name = order_form::order_name(order.kind, order.number);
        match order.edit {
            Ok(target) => {
                let tooltip = t!("SyntheticDom.edit_order", order = name.as_str()).to_string();
                let edit = self.edit_request(target, name, look);
                button
                    .tooltip(tooltip)
                    .on_click(move |_, window, cx| edit.open(window, cx))
                    .into_any_element()
            }
            Err(reason) => button
                .disabled(true)
                .tooltip(order_form::locked_text(reason))
                .into_any_element(),
        }
    }

    /// An order that cannot change is listed disabled.
    fn order_menu(&self, button: Button, orders: &[RowOrder], look: &Look) -> AnyElement {
        let items: Vec<(String, Option<EditRequest>)> = orders
            .iter()
            .map(|order| {
                let name = order_form::order_name(order.kind, order.number);
                let lots = order.left.normalize().to_string();
                let order_name = name.as_str();
                let label = match order.edit {
                    Ok(_) => t!("SyntheticDom.order_item", order = order_name, lots = lots),
                    Err(Locked::Executing) => t!(
                        "SyntheticDom.order_item_executing",
                        order = order_name,
                        lots = lots
                    ),
                    Err(_) => t!(
                        "SyntheticDom.order_item_locked",
                        order = order_name,
                        lots = lots
                    ),
                }
                .to_string();
                let edit = order
                    .edit
                    .ok()
                    .map(|target| self.edit_request(target, name, look));
                (label, edit)
            })
            .collect();
        button
            .tooltip(t!("SyntheticDom.row_orders").to_string())
            .dropdown_menu(move |menu, _, _| {
                items.iter().fold(menu, |menu, (label, edit)| {
                    let item = PopupMenuItem::new(label.clone());
                    menu.item(match edit.clone() {
                        Some(edit) => item.on_click(move |_, window, cx| edit.open(window, cx)),
                        None => item.disabled(true),
                    })
                })
            })
            .into_any_element()
    }

    fn edit_request(&self, order: EditableOrder, order_name: String, look: &Look) -> EditRequest {
        EditRequest {
            backend_api: self.backend_api.clone(),
            order,
            order_name,
            cycle_name: look.cycle_name.clone(),
        }
    }
}

/// What a click on an order needs, cloned into its handler.
#[derive(Clone)]
struct EditRequest {
    backend_api: BackendAPI,
    order: EditableOrder,
    /// From `order_form::order_name`.
    order_name: String,
    cycle_name: SharedString,
}

impl EditRequest {
    fn open(&self, window: &mut Window, cx: &mut App) {
        order_form::open_edit(
            self.backend_api.clone(),
            self.order,
            &self.order_name,
            &self.cycle_name,
            window,
            cx,
        );
    }
}

/// What every row of one ladder draws by.
struct Look {
    /// The ruler's side and its prices, from the best through the level.
    measured: Option<(BookSide, RangeInclusive<Decimal>)>,
    /// The most lots on a drawn row: the full volume bar.
    most: Decimal,
    /// Best ask and bid buckets.
    best: [Option<Decimal>; 2],
    clickable: bool,
    step: Decimal,
    cycle_name: SharedString,
}

/// One price of the grid: whole lots on each side, if occupied, and the
/// cycle's orders on it.
struct Row<'a> {
    price: Decimal,
    ask: Option<Decimal>,
    bid: Option<Decimal>,
    orders: Option<&'a RowOrders>,
}

impl Row<'_> {
    /// Both sides on one price — the two bests — rarely meet.
    fn lots(&self) -> Option<Decimal> {
        match (self.ask, self.bid) {
            (Some(ask), Some(bid)) => ask.checked_add(bid),
            (lots, None) | (None, lots) => lots,
        }
    }
}

/// Whole rows seen each way from the centre row; all drawn ones until the
/// ladder is first measured.
fn visible_half(height: Pixels, row_height: Pixels) -> i64 {
    let (height, row_height) = (height.as_f32(), row_height.as_f32());
    if height <= 0. || row_height <= 0. {
        return HALF_ROWS;
    }
    let half = ((height / row_height - 1.) / 2.).floor().max(0.);
    (half as i64).min(HALF_ROWS)
}

/// «↑2» over the orders column: this many orders lie past the edge; the
/// tooltip lists them. `None` when there are none.
fn edge_marker<'a>(
    id: &'static str,
    arrow: &str,
    beyond: impl Iterator<Item = (&'a Decimal, &'a RowOrders)>,
    step: Decimal,
    cx: &App,
) -> Option<AnyElement> {
    let lines: Vec<String> = beyond
        .flat_map(|(price, row)| row.orders().iter().map(move |order| (price, order)))
        .map(|(price, order)| {
            t!(
                "SyntheticDom.beyond_order",
                order = order_form::order_name(order.kind, order.number),
                lots = order.left.normalize().to_string(),
                price = format_price(*price, step)
            )
            .to_string()
        })
        .collect();
    if lines.is_empty() {
        return None;
    }
    let text = format!("{arrow}{}", lines.len());
    let tooltip = SharedString::from(lines.join("\n"));
    Some(
        div()
            .id(id)
            .flex_none()
            .text_color(cx.theme().info)
            .font_weight(FontWeight::SEMIBOLD)
            .child(text)
            .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
            .into_any_element(),
    )
}

fn cycle_content(cycle: &Cycle, compression: u32) -> Content {
    if cycle.status == CycleStatus::Failed {
        return Content::Message(Message::Stopped);
    }
    if !cycle.is_ready {
        return Content::Message(Message::NotReady);
    }
    match synthetic_book(cycle, compression) {
        Err(error) => Content::Failed(error),
        Ok(book) if book.is_empty() => Content::Message(Message::NotEnoughQuotes),
        Ok(book) => {
            let orders = row_orders(cycle, book.display_step());
            Content::Book {
                book,
                orders,
                cycle_name: cycle_label(cycle).into(),
            }
        }
    }
}

/// By kind, not by side: an exit's kind tells its purpose.
fn kind_tag(kind: OrderKind) -> Tag {
    let (tag, text) = match kind {
        OrderKind::Open => (Tag::info(), t!("SyntheticDom.entry")),
        OrderKind::TakeProfit => (Tag::success(), t!("SyntheticDom.take_profit")),
        OrderKind::StopLoss => (Tag::warning(), t!("SyntheticDom.stop_loss")),
    };
    tag.outline().small().child(text.to_string())
}

/// `above` marks orders past the top edge, before «Orders».
fn column_heads(above: Option<AnyElement>, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .flex_none()
        .h(ROW_HEIGHT)
        .px_2()
        .gap_2()
        .text_xs()
        .bg(theme.table_head)
        .text_color(theme.table_head_foreground)
        .child(
            div()
                .flex_1()
                .text_right()
                .child(t!("SyntheticDom.volume").to_string()),
        )
        .child(
            div()
                .flex_1()
                .text_right()
                .child(t!("SyntheticDom.price").to_string()),
        )
        .child(
            h_flex()
                .flex_none()
                .w(ORDERS_WIDTH)
                .justify_end()
                .gap_1()
                // The marker first: the label keeps its place over the orders.
                .children(above)
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .child(t!("SyntheticDom.orders").to_string()),
                ),
        )
}

fn message_text(message: Message) -> String {
    match message {
        Message::SelectSpread => t!("SyntheticDom.select_spread"),
        Message::CyclesFailed => t!("SyntheticDom.cycles_failed"),
        Message::NoCycle => t!("SyntheticDom.no_cycle"),
        Message::NotReady => t!("SyntheticDom.not_ready"),
        Message::Stopped => t!("SyntheticDom.stopped"),
        Message::NotEnoughQuotes => t!("SyntheticDom.not_enough_quotes"),
    }
    .to_string()
}

fn error_text(error: &BookError) -> String {
    match error {
        BookError::Calculation => t!("SyntheticDom.error_calculation"),
        BookError::UnreadableTradingSignalFormula => {
            t!("SyntheticDom.error_trading_signal_formula")
        }
        BookError::NoTickers => t!("SyntheticDom.error_no_tickers"),
        BookError::UnknownTicker(ticker) => {
            t!(
                "SyntheticDom.error_unknown_ticker",
                ticker = ticker.as_str()
            )
        }
        BookError::DuplicateTicker(ticker) => {
            t!(
                "SyntheticDom.error_duplicate_ticker",
                ticker = ticker.as_str()
            )
        }
        BookError::InvalidSteps(ticker) => {
            t!("SyntheticDom.error_steps", ticker = ticker.as_str())
        }
        BookError::InvalidLot(ticker) => t!("SyntheticDom.error_lot", ticker = ticker.as_str()),
        BookError::NoLots => t!("SyntheticDom.error_no_lots"),
        BookError::LotNotMultipleOfStep { ticker, lot, step } => t!(
            "SyntheticDom.error_lot_step",
            ticker = ticker.as_str(),
            lot = lot.to_string(),
            step = step.to_string()
        ),
        BookError::CrossedBook(ticker) => {
            t!("SyntheticDom.error_crossed", ticker = ticker.as_str())
        }
        BookError::NoDirection(ticker) => {
            t!("SyntheticDom.error_no_direction", ticker = ticker.as_str())
        }
        BookError::DirectionChanges(ticker) => {
            t!(
                "SyntheticDom.error_direction_changes",
                ticker = ticker.as_str()
            )
        }
        BookError::NoTick => t!("SyntheticDom.error_no_tick"),
    }
    .to_string()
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

impl Render for SyntheticDom {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (danger, muted) = (theme.danger, theme.muted_foreground);
        let text = |text: String, color: Hsla| {
            centered(div().px_2().text_sm().text_color(color).child(text))
        };
        let body = match &self.content {
            Content::Loading => centered(Spinner::new()),
            Content::Message(message) => text(message_text(*message), muted),
            Content::Failed(error) => text(error_text(error), danger),
            Content::Book {
                book,
                orders,
                cycle_name,
            } => self.ladder_rows(book, orders, cycle_name, window, cx),
        };
        Frame::new(body).header(self.header(cx))
    }
}

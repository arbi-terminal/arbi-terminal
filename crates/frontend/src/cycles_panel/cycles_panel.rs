use std::{collections::HashSet, rc::Rc};

use backend::api::service::{
    queries::GetTrades,
    results::{Cycle, Group, Order},
};
use gpui_kit::{
    component::{
        ActiveTheme as _, Disableable as _, IconName, Selectable as _, Sizable as _,
        WindowExt as _,
        button::{Button, ButtonGroup, ButtonVariants as _},
        collapsible::Collapsible,
        dialog::DialogFooter,
        h_flex,
        menu::{DropdownMenu as _, PopupMenuItem},
        notification::Notification,
        scroll::ScrollableElement as _,
        tab::{Tab as KitTab, TabBar},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;
use uuid::Uuid;

use super::{
    figures::sorted_groups,
    labels,
    listing::{SpreadFilter, Tab, visible},
    orders_table::{OrderControls, orders_table},
    titles::{cycle_title, group_title},
    trades_dialog::TradesDialog,
};
use crate::{
    BackendAPI,
    components::Frame,
    models::{
        CycleList, Cycles, CyclesEvent, SelectedSpread, cycle_label, order_side, selected_cycle,
    },
    order_form::{self, Deletion, EditableOrder},
};

/// How far a cycle's groups sit right of its title.
const GROUP_INDENT: Rems = rems(1.5);
/// Kept in every title row, with a menu or empty, so the metrics line up.
const ACTIONS_WIDTH: Rems = rems(1.5);

/// The cycles panel: each cycle opens into its groups, each group into its orders.
pub(crate) struct CyclesPanel {
    /// For the forms the panel opens; they call the backend themselves.
    backend_api: BackendAPI,
    cycles: Entity<Cycles>,
    selected_spread: Entity<SelectedSpread>,
    /// Cycles and groups the user has closed. Anything not in the set is
    /// open, so a new cycle starts open.
    collapsed: HashSet<Uuid>,
    /// Neither is kept between runs.
    tab: Tab,
    filter: SpreadFilter,
    _cycles_changed: Subscription,
    _cycles_events: Subscription,
    _selected_spread_changed: Subscription,
}

impl CyclesPanel {
    pub(crate) fn new(
        backend_api: BackendAPI,
        cycles: Entity<Cycles>,
        selected_spread: Entity<SelectedSpread>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let cycles_changed = cx.observe(&cycles, |_, _, cx| cx.notify());
        let cycles_events = cx.subscribe_in(
            &cycles,
            window,
            |_, _, event: &CyclesEvent, window, cx| match event {
                CyclesEvent::DeleteFailed { name } => window.push_notification(
                    Notification::error(
                        t!("CyclesPanel.delete_failed", name = name.as_str()).to_string(),
                    )
                    // Stays until closed: part of the cycle may already be deleted.
                    .autohide(false),
                    cx,
                ),
                CyclesEvent::DeleteOrderFailed { order, cycle } => window.push_notification(
                    Notification::error(
                        t!(
                            "CyclesPanel.delete_order_failed",
                            order = order.as_str(),
                            name = cycle.as_str()
                        )
                        .to_string(),
                    ),
                    cx,
                ),
            },
        );
        let selected_spread_changed = cx.observe(&selected_spread, |_, _, cx| cx.notify());
        Self {
            backend_api,
            cycles,
            selected_spread,
            collapsed: HashSet::new(),
            tab: Tab::Active,
            filter: SpreadFilter::All,
            _cycles_changed: cycles_changed,
            _cycles_events: cycles_events,
            _selected_spread_changed: selected_spread_changed,
        }
    }

    fn toggle(&mut self, id: Uuid, cx: &mut Context<Self>) {
        if !self.collapsed.remove(&id) {
            self.collapsed.insert(id);
        }
        cx.notify();
    }

    /// `selected`: the cycle the chart shows.
    fn cycle(&self, cycle: &Cycle, selected: bool, cx: &Context<Self>) -> Collapsible {
        let open = !self.collapsed.contains(&cycle.id);
        let spread_id = cycle.spread_id;
        let name = Button::new(SharedString::from(format!("cycle-name-{}", cycle.id)))
            .link()
            .max_w_full()
            .label(cycle.name.clone())
            .tooltip(cycle_label(cycle))
            .on_click(cx.listener(move |panel, _, _, cx| {
                panel.selected_spread.update(cx, |selected_spread, cx| {
                    selected_spread.select_id(spread_id, cx)
                })
            }));
        let theme = cx.theme();
        let row = title_row(
            cycle.id,
            open,
            cycle_title(cycle, name, cx),
            Some(self.cycle_actions(cycle, cx)),
            cx,
        )
        .when(selected, |this| this.bg(theme.list_active));
        Collapsible::new()
            .open(open)
            .border_b_1()
            .border_color(theme.border)
            .child(row)
            // Built only when shown: closed content costs nothing.
            .when(open, |this| {
                this.content(
                    v_flex().pl(GROUP_INDENT).children(
                        sorted_groups(cycle.groups.values())
                            .into_iter()
                            .map(|group| self.group(cycle, group, cx)),
                    ),
                )
            })
    }

    /// «⋯» with the cycle's commands; a spinner while it is being deleted.
    fn cycle_actions(&self, cycle: &Cycle, cx: &Context<Self>) -> AnyElement {
        let id = cycle.id;
        let deleting = self.cycles.read(cx).is_deleting(id);
        let label = if deleting {
            t!("CyclesPanel.deleting_cycle")
        } else {
            t!("CyclesPanel.cycle_actions")
        }
        .to_string();
        let button = Button::new(SharedString::from(format!("cycle-actions-{id}")))
            .outline()
            .small()
            .icon(IconName::Ellipsis)
            .accessibility_label(label.clone())
            .tooltip(label);
        if deleting {
            return button.loading(true).into_any_element();
        }
        let cycles = self.cycles.clone();
        let name = cycle_label(cycle);
        button
            .dropdown_menu(move |menu, _, _| {
                let cycles = cycles.clone();
                let name = name.clone();
                menu.item(
                    PopupMenuItem::new(t!("CyclesPanel.delete_cycle").to_string()).on_click(
                        move |_, window, cx| {
                            confirm_delete(
                                cycles.clone(),
                                id,
                                name.clone(),
                                t!("CyclesPanel.delete_description").to_string(),
                                window,
                                cx,
                            )
                        },
                    ),
                )
            })
            .into_any_element()
    }

    fn group(&self, cycle: &Cycle, group: &Group, cx: &Context<Self>) -> Collapsible {
        let open = !self.collapsed.contains(&group.id);
        Collapsible::new()
            .open(open)
            .child(title_row(
                group.id,
                open,
                group_title(group, cx),
                Some(self.group_actions(cycle, group, cx)),
                cx,
            ))
            .when(open, |this| {
                this.content(orders_table(
                    cycle.direction,
                    group,
                    |order| self.order_controls(cycle, group, order, cx),
                    cx,
                ))
            })
    }

    /// «⋯» with the commands that add orders to the group; disabled, with
    /// the reason in the tooltip, while the cycle takes no orders or is
    /// being deleted.
    fn group_actions(&self, cycle: &Cycle, group: &Group, cx: &Context<Self>) -> AnyElement {
        let label = t!("CyclesPanel.group_actions").to_string();
        let button = Button::new(SharedString::from(format!("group-actions-{}", group.id)))
            .outline()
            .small()
            .icon(IconName::Ellipsis)
            .accessibility_label(label.clone());
        let target = if self.cycles.read(cx).is_deleting(cycle.id) {
            Err(t!("CyclesPanel.deleting_cycle"))
        } else {
            // Not `Active` is the only reason a group takes no orders.
            order_form::group_target(cycle, group).ok_or_else(|| t!("CyclesPanel.group_not_active"))
        };
        let target = match target {
            Ok(target) => target,
            Err(reason) => {
                return button
                    .tooltip(reason.to_string())
                    .disabled(true)
                    .into_any_element();
            }
        };
        let backend_api = self.backend_api.clone();
        let cycles = self.cycles.clone();
        let name = SharedString::from(cycle_label(cycle));
        // No market at hand here: every level starts empty.
        button
            .tooltip(label)
            .dropdown_menu(move |menu, _, _| {
                order_form::kind_menu(menu, &backend_api, &cycles, target, None, None, &name)
            })
            .into_any_element()
    }

    /// The order's name, a link to changing it while it can change, and
    /// «⋯» with its commands; a spinner while it or its cycle is being
    /// deleted. Its trades can always be viewed; changing and deleting are
    /// disabled while it cannot change.
    fn order_controls(
        &self,
        cycle: &Cycle,
        group: &Group,
        order: &Order,
        cx: &Context<Self>,
    ) -> OrderControls {
        let name = order_form::order_name(order.opder_kind, order.number);
        let actions_id = SharedString::from(format!("order-actions-{}", order.id));
        let cycles = self.cycles.read(cx);
        let deleting = cycles.is_deleting_order(order.id) || cycles.is_deleting(cycle.id);
        let label = if deleting {
            t!("CyclesPanel.deleting_order").to_string()
        } else {
            t!("CyclesPanel.order_actions").to_string()
        };
        let button = Button::new(actions_id)
            .ghost()
            .xsmall()
            .icon(IconName::Ellipsis)
            .accessibility_label(label.clone());
        if deleting {
            return OrderControls {
                name: div().child(name).into_any_element(),
                actions: button.tooltip(label).loading(true).into_any_element(),
            };
        }
        let cycle_name = cycle_label(cycle);
        let trades_title = t!(
            "CyclesPanel.trades_title",
            cycle = cycle_name.as_str(),
            direction = labels::cycle_direction_text(cycle.direction).as_str(),
            order = name.as_str(),
            side = labels::side_text(order_side(cycle.direction, order.opder_kind)).as_str()
        )
        .to_string();
        let trades_query = GetTrades {
            cycle_id: cycle.id,
            synthetic_order_id: Some(order.id),
        };
        let edit = order_form::editable(cycle, group, order)
            .ok()
            .map(|target| OrderEdit {
                backend_api: self.backend_api.clone(),
                cycles: self.cycles.clone(),
                target,
                order_name: name.clone(),
                cycle_name,
            });
        let name = match &edit {
            Some(edit) => {
                let link_edit = edit.clone();
                Button::new(SharedString::from(format!("order-name-{}", order.id)))
                    .link()
                    .label(name)
                    .on_click(move |_, window, cx| link_edit.open(window, cx))
                    .into_any_element()
            }
            None => div().child(name).into_any_element(),
        };
        let backend_api = self.backend_api.clone();
        let actions = button.tooltip(label).dropdown_menu(move |menu, _, _| {
            let (backend_api, title) = (backend_api.clone(), trades_title.clone());
            let (change, delete) = (edit.clone(), edit.clone());
            menu.item(
                PopupMenuItem::new(t!("CyclesPanel.view_trades").to_string()).on_click(
                    move |_, window, cx| {
                        TradesDialog::open(
                            backend_api.clone(),
                            trades_query,
                            title.clone(),
                            window,
                            cx,
                        )
                    },
                ),
            )
            .item(
                PopupMenuItem::new(t!("CyclesPanel.edit_order").to_string())
                    .disabled(change.is_none())
                    .when_some(change, |item, change| {
                        item.on_click(move |_, window, cx| change.open(window, cx))
                    }),
            )
            .item(
                PopupMenuItem::new(t!("CyclesPanel.delete_order").to_string())
                    .disabled(delete.is_none())
                    .when_some(delete, |item, delete| {
                        item.on_click(move |_, window, cx| delete.delete(window, cx))
                    }),
            )
        });
        OrderControls {
            name,
            actions: actions.into_any_element(),
        }
    }

    fn cycles(&self, list: &[Cycle], cx: &Context<Self>) -> Div {
        let spread_id = self.selected_spread.read(cx).id();
        let shown = visible(list, self.tab, self.filter, spread_id);
        if shown.is_empty() {
            let text = match (self.filter, spread_id, self.tab) {
                (SpreadFilter::Selected, None, _) => t!("CyclesPanel.select_spread"),
                (_, _, Tab::Active) => t!("CyclesPanel.no_active_cycles"),
                (_, _, Tab::Finished) => t!("CyclesPanel.no_finished_cycles"),
            };
            return message(text, cx.theme().muted_foreground);
        }
        let selected = selected_cycle(list, spread_id).map(|cycle| cycle.id);
        v_flex().px_2().children(
            shown
                .into_iter()
                .map(|cycle| self.cycle(cycle, selected == Some(cycle.id), cx)),
        )
    }

    fn failed(&self, cx: &Context<Self>) -> Div {
        v_flex()
            .p_2()
            .gap_2()
            .items_start()
            .child(message(t!("CyclesPanel.failed"), cx.theme().danger))
            .child(
                Button::new("cycles-retry")
                    .small()
                    .label(t!("CyclesPanel.retry").to_string())
                    .on_click(cx.listener(|panel, _, _, cx| {
                        panel.cycles.update(cx, |cycles, cx| cycles.reload(cx))
                    })),
            )
    }

    /// Tabs on the left; the spread filter on the right.
    fn toolbar(&self, cx: &Context<Self>) -> Div {
        let tabs = TabBar::new("cycles-tabs")
            .underline()
            .xsmall()
            .selected_index(self.tab.index())
            .children(Tab::ALL.map(|tab| KitTab::new().label(tab_label(tab))))
            .on_click(cx.listener(|panel, ix: &usize, _, cx| {
                if let Some(tab) = Tab::ALL.get(*ix) {
                    panel.tab = *tab;
                    cx.notify();
                }
            }));
        let filter_button = |filter: SpreadFilter, id: &'static str, label: String| {
            Button::new(id)
                .label(label)
                .selected(self.filter == filter)
                .on_click(cx.listener(move |panel, _, _, cx| {
                    panel.filter = filter;
                    cx.notify();
                }))
        };
        h_flex()
            .w_full()
            .justify_between()
            .gap_4()
            .child(tabs)
            .child(
                h_flex()
                    .flex_none()
                    .gap_2()
                    .child(t!("CyclesPanel.spread_filter").to_string())
                    .child(
                        ButtonGroup::new("cycles-spread-filter")
                            .ghost()
                            .xsmall()
                            .child(filter_button(
                                SpreadFilter::Selected,
                                "cycles-filter-selected",
                                t!("CyclesPanel.filter_selected").to_string(),
                            ))
                            .child(filter_button(
                                SpreadFilter::All,
                                "cycles-filter-all",
                                t!("CyclesPanel.filter_all").to_string(),
                            )),
                    ),
            )
    }
}

fn tab_label(tab: Tab) -> String {
    match tab {
        Tab::Active => t!("CyclesPanel.tab_active"),
        Tab::Finished => t!("CyclesPanel.tab_finished"),
    }
    .to_string()
}

/// Asks before deleting a cycle: it cannot be brought back. The dialog does
/// not wait for the backend; the cycle's row shows the progress.
fn confirm_delete(
    cycles: Entity<Cycles>,
    id: Uuid,
    name: String,
    description: String,
    window: &mut Window,
    cx: &mut App,
) {
    open_delete_dialog(
        t!("CyclesPanel.delete_title", name = name.as_str()).to_string(),
        description,
        move |cx| cycles.update(cx, |cycles, cx| cycles.delete(id, cx)),
        window,
        cx,
    );
}

/// Enter does nothing: the dialog takes it whatever is focused, so an Enter
/// pressed on «Cancel» would delete.
fn open_delete_dialog(
    title: String,
    description: String,
    on_delete: impl Fn(&mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let on_delete = Rc::new(on_delete);
    window.open_alert_dialog(cx, move |alert, _, _| {
        let on_delete = on_delete.clone();
        let cancel = Button::new("cycles-delete-cancel")
            .label(t!("CyclesPanel.cancel").to_string())
            .on_click(|_, window, cx| window.close_dialog(cx));
        let delete = Button::new("cycles-delete")
            .danger()
            .label(t!("CyclesPanel.delete").to_string())
            .on_click(move |event, window, cx| {
                // The second click of a double click on the menu item.
                if event.click_count() > 1 {
                    return;
                }
                on_delete(cx);
                window.close_dialog(cx);
            });
        alert
            .title(title.clone())
            .description(description.clone())
            .footer(DialogFooter::new().child(cancel).child(delete))
            .on_ok(|_, _, _| false)
    });
}

/// What an order's commands need, cloned into each menu item.
#[derive(Clone)]
struct OrderEdit {
    backend_api: BackendAPI,
    cycles: Entity<Cycles>,
    target: EditableOrder,
    /// As the panel names it («TP 1»).
    order_name: String,
    cycle_name: String,
}

impl OrderEdit {
    fn open(&self, window: &mut Window, cx: &mut App) {
        order_form::open_edit(
            self.backend_api.clone(),
            self.target,
            &self.order_name,
            &self.cycle_name,
            window,
            cx,
        );
    }

    fn delete(&self, window: &mut Window, cx: &mut App) {
        match order_form::deletion(&self.target) {
            Deletion::Order => confirm_delete_order(self.clone(), window, cx),
            Deletion::Cycle => confirm_delete(
                self.cycles.clone(),
                self.target.cycle_id(),
                self.cycle_name.clone(),
                t!("CyclesPanel.last_entry_description").to_string(),
                window,
                cx,
            ),
            Deletion::LastEntryOfGroup => window.push_notification(
                Notification::warning(t!("CyclesPanel.delete_last_entry_of_group").to_string()),
                cx,
            ),
            Deletion::OverBudget => window.push_notification(
                Notification::warning(t!("CyclesPanel.delete_order_over_budget").to_string()),
                cx,
            ),
        }
    }
}

/// No undo: a deleted stop loss leaves the position unprotected.
fn confirm_delete_order(order: OrderEdit, window: &mut Window, cx: &mut App) {
    let title = t!(
        "CyclesPanel.delete_order_title",
        order = order.order_name.as_str(),
        name = order.cycle_name.as_str()
    )
    .to_string();
    open_delete_dialog(
        title,
        t!("CyclesPanel.delete_order_description").to_string(),
        move |cx| {
            let command = order.target.delete_command();
            let (order_name, cycle_name) = (order.order_name.clone(), order.cycle_name.clone());
            order.cycles.update(cx, |cycles, cx| {
                cycles.delete_order(command, order_name, cycle_name, cx)
            });
        },
        window,
        cx,
    );
}

fn title_row(
    id: Uuid,
    open: bool,
    title: impl IntoElement,
    actions: Option<AnyElement>,
    cx: &Context<CyclesPanel>,
) -> Div {
    let (icon, label) = if open {
        (IconName::ChevronDown, t!("CyclesPanel.collapse"))
    } else {
        (IconName::ChevronRight, t!("CyclesPanel.expand"))
    };
    let label = label.to_string();
    h_flex()
        .w_full()
        .gap_2()
        .py_1p5()
        .pr_2()
        .child(
            Button::new(SharedString::from(format!("toggle-{id}")))
                .ghost()
                .xsmall()
                .flex_none()
                .icon(icon)
                .accessibility_label(label.clone())
                .tooltip(label)
                .on_click(cx.listener(move |panel, _, _, cx| panel.toggle(id, cx))),
        )
        .child(div().flex_1().min_w_0().child(title))
        .child(
            h_flex()
                .flex_none()
                .w(ACTIONS_WIDTH)
                .justify_end()
                .children(actions),
        )
}

fn message(text: impl Into<SharedString>, color: Hsla) -> Div {
    div().p_2().text_sm().text_color(color).child(text.into())
}

impl Render for CyclesPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let body = match self.cycles.read(cx).list() {
            CycleList::Loading => message(t!("CyclesPanel.loading"), muted),
            CycleList::Failed => self.failed(cx),
            CycleList::Loaded(list) => self.cycles(list, cx),
        };
        Frame::new(v_flex().size_full().child(body).overflow_y_scrollbar()).header(self.toolbar(cx))
    }
}

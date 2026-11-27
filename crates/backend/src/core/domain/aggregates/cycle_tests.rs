use super::*;

// Cycle creation and validation

#[test]
fn create_preserves_assets_without_lots_and_rejects_missing_or_invalid_lots() {
    for size in [
        None,
        Some(Decimal::ZERO),
        Some(-Decimal::ONE),
        Some(dec!(0.5)),
        Some(dec!(2)),
    ] {
        let mut signal = asset("B", false, Decimal::ONE);
        signal.synthetic_lot = None;
        let mut trading = asset("A", true, Decimal::ONE);
        trading.tick_step_price_in_variation_margin_currency = Some(dec!(1.25));
        trading.synthetic_lot = size.map(|size| SyntheticLot {
            size,
            is_direct: true,
            maker_fee: Fee {
                fix_per_unit: dec!(0.12),
                rate_per_unit: dec!(0.0003),
            },
            taker_fee: Fee {
                fix_per_unit: dec!(0.45),
                rate_per_unit: dec!(0.0006),
            },
        });
        let result = Cycle::create(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "Optional lots",
            TradeDirection::Buy,
            "{{A}} - {{B}}",
            dec!(10),
            &[trading, signal],
            &[OrderDescription {
                order_kind: OrderKind::Open,
                price: dec!(100),
                qty: Decimal::ONE,
            }],
        );
        match size {
            None => assert!(matches!(result, Err(CycleError::NoPositiveSyntheticLot))),
            Some(size) if size <= Decimal::ZERO || size.fract() != Decimal::ZERO => {
                assert!(matches!(
                    result,
                    Err(CycleError::InvalidSyntheticLotSize { .. })
                ));
            }
            Some(_) => {
                let cycle = result.unwrap();
                assert_eq!(cycle.assets.len(), 2);
                assert!(cycle.assets["A@X"].synthetic_lot.is_some());
                assert!(cycle.assets["B@X"].synthetic_lot.is_none());
                let restored: Cycle =
                    serde_json::from_value(serde_json::to_value(cycle).unwrap()).unwrap();
                assert!(restored.assets["B@X"].synthetic_lot.is_none());
                let asset = &restored.assets["A@X"];
                assert_eq!(
                    asset.tick_step_price_in_variation_margin_currency,
                    Some(dec!(1.25))
                );
                let lot = asset.synthetic_lot.as_ref().unwrap();
                assert_eq!(lot.maker_fee.fix_per_unit, dec!(0.12));
                assert_eq!(lot.maker_fee.rate_per_unit, dec!(0.0003));
                assert_eq!(lot.taker_fee.fix_per_unit, dec!(0.45));
                assert_eq!(lot.taker_fee.rate_per_unit, dec!(0.0006));
            }
        }
    }

    for size in [Decimal::ZERO, -Decimal::ONE, dec!(0.5)] {
        assert!(matches!(
            Cycle::create(
                Uuid::new_v4(),
                Uuid::new_v4(),
                "Invalid lot",
                TradeDirection::Buy,
                "{{A}} - {{B}}",
                dec!(10),
                &[asset("A", true, Decimal::ONE), asset("B", false, size)],
                &[],
            ),
            Err(CycleError::InvalidSyntheticLotSize { .. })
        ));
    }
}

#[test]
fn create_rejects_inactive_assets_with_and_without_synthetic_lots() {
    for with_lot in [true, false] {
        let mut inactive = asset("B", false, Decimal::ONE);
        inactive.is_active = false;
        if !with_lot {
            inactive.synthetic_lot = None;
        }
        let error = Cycle::create(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "Inactive asset",
            TradeDirection::Buy,
            "{{A}} - {{B}}",
            dec!(10),
            &[asset("A", true, Decimal::ONE), inactive],
            &[OrderDescription {
                order_kind: OrderKind::Open,
                price: dec!(100),
                qty: Decimal::ONE,
            }],
        )
        .unwrap_err();
        assert!(
            matches!(error, CycleError::AssetNotActive { account_id, trade_ticker }
            if account_id == "test-account" && trade_ticker == "B@X")
        );
    }
}

#[test]
fn create_uses_provided_schedule_on_the_first_order_book_snapshot() {
    for active_window in [Some(true), Some(false), None] {
        let mut description = asset("A", true, Decimal::ONE);
        match active_window {
            Some(true) => {}
            Some(false) => {
                description.schedule_intervals[0].start_time = Utc::now() + Duration::days(1);
                description.schedule_intervals[0].end_time = Utc::now() + Duration::days(2);
            }
            None => description.schedule_intervals.clear(),
        }
        let expected_schedule = serde_json::to_value(&description.schedule_intervals).unwrap();
        let mut cycle = Cycle::create(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "Initial schedule",
            TradeDirection::Buy,
            "{{A}}",
            dec!(10),
            &[description],
            &[OrderDescription {
                order_kind: OrderKind::Open,
                price: dec!(100),
                qty: Decimal::ONE,
            }],
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(&cycle.assets["A@X"].schedule_intervals).unwrap(),
            expected_schedule
        );
        assert!(!cycle.is_ready);

        snapshot(&mut cycle, dec!(99), dec!(98));

        assert_eq!(cycle.is_ready, active_window == Some(true));
        assert_eq!(cycle.active_lot.is_some(), active_window == Some(true));
        assert_eq!(cycle.status, CycleStatus::Active);
    }
}

#[test]
fn zero_quantity_orders_cannot_be_created_or_added() {
    let orders = [OrderDescription {
        order_kind: OrderKind::Open,
        price: dec!(80),
        qty: Decimal::ZERO,
    }];
    let create_error = Cycle::create(
        Uuid::new_v4(),
        Uuid::new_v4(),
        "Invalid quantity",
        TradeDirection::Buy,
        "{{A}}",
        dec!(10),
        &[asset("A", true, Decimal::ONE)],
        &orders,
    )
    .unwrap_err();

    let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
    let group_id = reference(&cycle, 1).group_id;
    let before = serde_json::to_value(&cycle).unwrap();
    let add_error = cycle.add_orders(group_id, &orders).unwrap_err();

    for error in [create_error, add_error] {
        assert!(matches!(
            error,
            CycleError::InvalidOrderQuantity { qty, filled_qty }
                if qty == Decimal::ZERO && filled_qty == Decimal::ZERO
        ));
    }
    assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
}

#[test]
fn creation_checks_the_total_opening_qty_and_excludes_exit_orders() {
    let opening_qty_limit = dec!(10);
    for second_opening_qty in [dec!(6), dec!(7)] {
        let orders = [
            (OrderKind::Open, dec!(4)),
            (OrderKind::Open, second_opening_qty),
            (OrderKind::TakeProfit, dec!(10)),
            (OrderKind::StopLoss, dec!(10)),
        ]
        .map(|(order_kind, qty)| OrderDescription {
            order_kind,
            qty,
            price: dec!(100),
        });
        let result = Cycle::create(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "Opening limit",
            TradeDirection::Buy,
            "{{A}}",
            opening_qty_limit,
            &[asset("A", true, Decimal::ONE)],
            &orders,
        );
        if second_opening_qty == dec!(6) {
            let cycle = result.unwrap();
            assert_eq!(cycle.opening_qty_limit, opening_qty_limit);
            assert_eq!(cycle.groups.values().next().unwrap().opening_qty, dec!(10));
        } else {
            assert!(matches!(
                result,
                Err(CycleError::OpeningQtyLimitExceeded { opening_qty_limit: limit })
                    if limit == opening_qty_limit
            ));
        }
    }
}

#[test]
fn create_numbers_group_and_orders_in_description_order_per_kind() {
    let expected = [
        (OrderKind::Open, 101, 1),
        (OrderKind::TakeProfit, 102, 1),
        (OrderKind::Open, 103, 2),
        (OrderKind::StopLoss, 104, 1),
        (OrderKind::TakeProfit, 105, 2),
        (OrderKind::StopLoss, 106, 2),
    ];
    let descriptions: Vec<_> = expected
        .iter()
        .map(|(kind, price, _)| OrderDescription {
            order_kind: *kind,
            price: Decimal::from(*price),
            qty: Decimal::ONE,
        })
        .collect();
    let cycle = Cycle::create(
        Uuid::new_v4(),
        Uuid::new_v4(),
        "Numbered cycle",
        TradeDirection::Buy,
        "{{A}}",
        dec!(10),
        &[asset("A", true, Decimal::ONE)],
        &descriptions,
    )
    .unwrap();
    let group = cycle.groups.values().next().unwrap();
    assert_eq!(group.number, Some(1));
    for (kind, price, number) in expected {
        let order = group
            .orders
            .values()
            .find(|order| order.price == Decimal::from(price))
            .unwrap();
        assert_eq!(order.order_kind, kind);
        assert_eq!(order.number, Some(number));
    }
}

// Order selection

#[test]
fn price_conditions_use_the_correct_spread_and_include_the_threshold() {
    for (direction, kind, threshold, lower_prices_trigger) in [
        (TradeDirection::Sell, OrderKind::Open, dec!(95), true),
        (
            TradeDirection::Sell,
            OrderKind::TakeProfit,
            dec!(105),
            false,
        ),
        (TradeDirection::Sell, OrderKind::StopLoss, dec!(105), true),
        (TradeDirection::Buy, OrderKind::Open, dec!(105), false),
        (TradeDirection::Buy, OrderKind::TakeProfit, dec!(95), true),
        (TradeDirection::Buy, OrderKind::StopLoss, dec!(95), false),
    ] {
        for offset in [-1, 0, 1] {
            let mut cycle = cycle(direction, &[(1, kind, threshold + Decimal::from(offset))]);
            opening_fills(&mut cycle, dec!(10));
            let expected = offset == 0 || (offset < 0) == lower_prices_trigger;
            assert_eq!(
                choose(&mut cycle, dec!(105), dec!(95)).is_some(),
                expected,
                "{direction:?} {kind:?}, offset {offset}"
            );
        }
    }
}

#[test]
fn price_order_depends_on_cycle_direction_and_order_kind() {
    for (direction, kind, prices, expected) in [
        (
            TradeDirection::Sell,
            OrderKind::Open,
            [dec!(90), dec!(100)],
            1,
        ),
        (
            TradeDirection::Sell,
            OrderKind::TakeProfit,
            [dec!(100), dec!(110)],
            2,
        ),
        (
            TradeDirection::Sell,
            OrderKind::StopLoss,
            [dec!(90), dec!(100)],
            1,
        ),
        (
            TradeDirection::Buy,
            OrderKind::Open,
            [dec!(100), dec!(110)],
            2,
        ),
        (
            TradeDirection::Buy,
            OrderKind::TakeProfit,
            [dec!(90), dec!(100)],
            1,
        ),
        (
            TradeDirection::Buy,
            OrderKind::StopLoss,
            [dec!(100), dec!(110)],
            2,
        ),
    ] {
        let mut cycle = cycle(direction, &[(1, kind, prices[0]), (2, kind, prices[1])]);
        opening_fills(&mut cycle, dec!(10));
        assert_eq!(
            choose(&mut cycle, dec!(100), dec!(100)),
            Some(reference(&cycle, expected)),
            "{direction:?} {kind:?}"
        );
    }
}

#[test]
fn priority_is_global_across_groups_and_skips_inapplicable_orders() {
    let mut cycle = cycle(
        TradeDirection::Sell,
        &[
            (1, OrderKind::Open, dec!(90)),
            (2, OrderKind::TakeProfit, dec!(110)),
        ],
    );
    opening_fills(&mut cycle, dec!(10));
    let mut sl_group = cycle.groups.values().next().unwrap().clone();
    sl_group.id = Uuid::new_v4();
    sl_group.orders = HashMap::from([(
        Uuid::from_u128(3),
        Order {
            id: Uuid::from_u128(3),
            number: None,
            order_kind: OrderKind::StopLoss,
            price: dec!(110),
            qty: dec!(10),
            filled_qty: Decimal::ZERO,
            avg_fill_spread: None,
            filled_amount: Some(Decimal::ZERO),
            fill_fees: Some(Decimal::ZERO),
            status: SyntheticOrderStatus::Waiting,
        },
    )]);
    cycle.groups.insert(sl_group.id, sl_group);

    // SL is not triggered yet, so it does not block TP.
    assert_eq!(
        choose(&mut cycle, dec!(105), dec!(95)),
        Some(reference(&cycle, 2))
    );
    assert_eq!(
        choose(&mut cycle, dec!(110), dec!(95)),
        Some(reference(&cycle, 3))
    );
    set_status(
        reference(&cycle, 3),
        &mut cycle,
        SyntheticOrderStatus::Failed,
    );
    assert_eq!(
        choose(&mut cycle, dec!(110), dec!(95)),
        Some(reference(&cycle, 2))
    );
    set_status(
        reference(&cycle, 2),
        &mut cycle,
        SyntheticOrderStatus::Finished,
    );
    assert_eq!(
        choose(&mut cycle, dec!(110), dec!(95)),
        Some(reference(&cycle, 1))
    );
}

#[test]
fn equal_prices_preserve_all_orders_and_use_stable_id_order() {
    let mut cycle = cycle(
        TradeDirection::Sell,
        &[
            (2, OrderKind::Open, dec!(90)),
            (1, OrderKind::Open, dec!(90)),
        ],
    );
    let mut another_group = cycle.groups.values().next().unwrap().clone();
    another_group.id = Uuid::new_v4();
    let mut third = another_group.orders.remove(&Uuid::from_u128(1)).unwrap();
    third.id = Uuid::from_u128(3);
    another_group.orders = HashMap::from([(third.id, third)]);
    cycle.groups.insert(another_group.id, another_group);

    for expected in [1, 2, 3] {
        let selected = choose(&mut cycle, dec!(105), dec!(95)).unwrap();
        assert_eq!(selected, reference(&cycle, expected));
        set_status(selected, &mut cycle, SyntheticOrderStatus::Finished);
    }
    assert!(choose(&mut cycle, dec!(105), dec!(95)).is_none());
}

#[test]
fn closing_quantity_accounts_for_both_tp_and_sl_with_sl_priority() {
    for (direction, tp_price, sl_price) in [
        (TradeDirection::Sell, dec!(110), dec!(100)),
        (TradeDirection::Buy, dec!(90), dec!(100)),
    ] {
        let mut cycle = cycle(
            direction,
            &[
                (1, OrderKind::TakeProfit, tp_price),
                (2, OrderKind::StopLoss, sl_price),
            ],
        );
        for (opened, take_profit, stop_loss, expected) in [
            (0, 0, 0, None),
            (1, 0, 0, Some(2)),
            (3, 2, 0, Some(2)),
            (3, 0, 2, Some(2)),
            (3, 2, 1, None),
            (3, 1, 2, None),
            (3, 3, 0, None),
            (3, 0, 3, None),
            (3, 3, 3, None),
            (3, 1, 1, Some(2)),
        ] {
            let group = cycle.groups.values_mut().next().unwrap();
            group.opening_filled_qty = Decimal::from(opened);
            group.take_profit_filled_qty = Decimal::from(take_profit);
            group.stop_loss_filled_qty = Decimal::from(stop_loss);
            let expected = expected.map(|id| reference(&cycle, id));
            assert_eq!(choose(&mut cycle, dec!(105), dec!(95)), expected);
        }
    }
}

#[test]
fn closing_order_waits_without_a_position_while_an_entry_is_pending() {
    for (direction, entry_price) in [
        (TradeDirection::Buy, dec!(90)),
        (TradeDirection::Sell, dec!(110)),
    ] {
        for kind in [OrderKind::TakeProfit, OrderKind::StopLoss] {
            let mut cycle = trade_cycle(direction, kind);
            let group_id = reference(&cycle, 1).group_id;
            cycle
                .add_orders(
                    group_id,
                    &[OrderDescription {
                        order_kind: OrderKind::Open,
                        price: entry_price,
                        qty: dec!(10),
                    }],
                )
                .unwrap();
            let group = cycle.groups.get_mut(&group_id).unwrap();
            group.opening_filled_qty = Decimal::ONE;
            let entry = group
                .orders
                .values_mut()
                .find(|order| order.order_kind == OrderKind::Open)
                .unwrap();
            entry.filled_qty = Decimal::ONE;

            apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
            apply_trade(&mut cycle, "trade-b", "B@X", dec!(3)).unwrap();
            assert_eq!(cycle.status, CycleStatus::Active);
            assert!(cycle.active_lot.is_none());
            assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Executing);
            assert_eq!(order(&cycle, 1).filled_qty, Decimal::ONE);
            let group = &cycle.groups[&group_id];
            assert_eq!(
                group.take_profit_filled_qty,
                if kind == OrderKind::TakeProfit {
                    Decimal::ONE
                } else {
                    Decimal::ZERO
                }
            );
            assert_eq!(
                group.stop_loss_filled_qty,
                if kind == OrderKind::StopLoss {
                    Decimal::ONE
                } else {
                    Decimal::ZERO
                }
            );

            cycle.is_persistence_needed = false;
            cycle.is_event_needed = false;
            snapshot(&mut cycle, dec!(100), dec!(100));

            assert!(cycle.active_lot.is_none());
            assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Waiting);
            assert!(cycle.is_persistence_needed && cycle.is_event_needed);
        }
    }
}

#[test]
fn inactive_order_statuses_are_not_selected() {
    let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
    let reference = reference(&cycle, 1);
    for status in [SyntheticOrderStatus::Failed, SyntheticOrderStatus::Finished] {
        set_status(reference, &mut cycle, status);
        assert!(choose(&mut cycle, dec!(105), dec!(95)).is_none());
    }
}

#[test]
fn active_lot_is_not_replaced_when_prices_change_or_sl_triggers() {
    let mut cycle = cycle(
        TradeDirection::Sell,
        &[
            (1, OrderKind::Open, dec!(90)),
            (2, OrderKind::StopLoss, dec!(110)),
        ],
    );
    snapshot(&mut cycle, dec!(105), dec!(95));
    let original = serde_json::to_value(cycle.active_lot.as_ref().unwrap()).unwrap();
    snapshot(&mut cycle, dec!(115), dec!(85));
    assert_eq!(
        serde_json::to_value(cycle.active_lot.as_ref().unwrap()).unwrap(),
        original
    );
    assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Executing);
    assert_eq!(order(&cycle, 2).status, SyntheticOrderStatus::Waiting);
}

#[test]
fn applicable_executing_order_is_kept_without_status_changes() {
    let mut cycle = cycle(
        TradeDirection::Sell,
        &[
            (1, OrderKind::Open, dec!(90)),
            (2, OrderKind::Open, dec!(80)),
        ],
    );
    set_status(
        reference(&cycle, 1),
        &mut cycle,
        SyntheticOrderStatus::Executing,
    );
    cycle.is_event_needed = false;
    cycle.is_persistence_needed = false;
    let before = serde_json::to_value(&cycle).unwrap();

    cycle.select_order_for_execution(dec!(105), dec!(95));

    assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Executing);
    assert_eq!(order(&cycle, 2).status, SyntheticOrderStatus::Waiting);
}

#[test]
fn executing_order_continues_between_lots_ahead_of_new_sl() {
    let mut cycle = cycle(
        TradeDirection::Sell,
        &[
            (1, OrderKind::Open, dec!(90)),
            (2, OrderKind::StopLoss, dec!(110)),
        ],
    );
    snapshot(&mut cycle, dec!(105), dec!(95));
    release_lot(&mut cycle);
    snapshot(&mut cycle, dec!(115), dec!(95));
    let lot = cycle.active_lot.as_ref().unwrap();
    assert_eq!(lot.synthetic_order_id, Uuid::from_u128(1));
    assert!(lot.legs["A@X"].client_order_id.is_empty());
    assert_eq!(order(&cycle, 1).filled_qty, Decimal::ONE);
    assert_eq!(order(&cycle, 2).status, SyntheticOrderStatus::Waiting);
}

#[test]
fn losing_price_condition_releases_executing_order_and_selects_sl() {
    let mut cycle = cycle(
        TradeDirection::Sell,
        &[
            (1, OrderKind::Open, dec!(90)),
            (2, OrderKind::StopLoss, dec!(110)),
        ],
    );
    snapshot(&mut cycle, dec!(105), dec!(95));
    release_lot(&mut cycle);
    snapshot(&mut cycle, dec!(115), dec!(85));
    assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Waiting);
    assert_eq!(order(&cycle, 2).status, SyntheticOrderStatus::Executing);
    assert_eq!(
        cycle.active_lot.as_ref().unwrap().synthetic_order_id,
        Uuid::from_u128(2)
    );
    assert!(cycle.is_persistence_needed && cycle.is_event_needed);
}

#[test]
fn next_order_is_selected_after_trade_handler_finishes_order() {
    let mut cycle = cycle(
        TradeDirection::Sell,
        &[
            (1, OrderKind::Open, dec!(90)),
            (2, OrderKind::StopLoss, dec!(110)),
        ],
    );
    snapshot(&mut cycle, dec!(105), dec!(95));
    let reference = reference(&cycle, 1);
    let group = cycle.groups.get_mut(&reference.group_id).unwrap();
    let order = group.orders.get_mut(&reference.synthetic_order_id).unwrap();
    order.filled_qty = order.qty - Decimal::ONE;
    group.opening_filled_qty = order.filled_qty;
    cycle
        .update_on_order_placed("A@X", "broker-A@X".into())
        .unwrap();
    apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
    assert!(cycle.active_lot.is_none());
    snapshot(&mut cycle, dec!(115), dec!(95));
    let group = &cycle.groups[&reference.group_id];
    let order = &group.orders[&reference.synthetic_order_id];
    assert_eq!(order.status, SyntheticOrderStatus::Finished);
    assert_eq!(order.filled_qty, order.qty);
    assert_eq!(group.opening_filled_qty, dec!(10));
    assert_eq!(
        cycle.active_lot.as_ref().unwrap().synthetic_order_id,
        Uuid::from_u128(2)
    );
}

#[test]
fn no_candidate_returns_order_to_waiting_and_persists_transition() {
    let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
    snapshot(&mut cycle, dec!(105), dec!(95));
    release_lot(&mut cycle);
    cycle.is_event_needed = false;
    cycle.is_persistence_needed = false;
    snapshot(&mut cycle, dec!(95), dec!(85));
    assert!(cycle.active_lot.is_none());
    assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Waiting);
    assert!(cycle.is_event_needed && cycle.is_persistence_needed);
}

// Order books and lot creation

#[test]
fn creates_exactly_one_lot_with_correct_leg_sides_for_open_and_close() {
    for direction in [TradeDirection::Buy, TradeDirection::Sell] {
        for kind in [OrderKind::Open, OrderKind::TakeProfit, OrderKind::StopLoss] {
            let threshold = match (direction, kind) {
                (TradeDirection::Buy, OrderKind::Open)
                | (TradeDirection::Sell, OrderKind::TakeProfit | OrderKind::StopLoss) => dec!(52),
                _ => dec!(48),
            };
            let mut cycle = cycle(direction, &[(1, kind, threshold)]);
            opening_fills(&mut cycle, dec!(10));
            let b = asset("B", false, dec!(3));
            cycle.assets.insert(
                b.trade_ticker.clone(),
                Asset {
                    account_id: b.account_id,
                    ticker: b.ticker,
                    trade_ticker: b.trade_ticker,
                    step_size: b.step_size,
                    tick_size: b.tick_size,
                    tick_step_price_in_variation_margin_currency: None,
                    synthetic_lot: b.synthetic_lot,
                    is_active: true,
                    schedule_intervals: cycle.assets["A@X"].schedule_intervals.clone(),
                    order_book: None,
                },
            );
            cycle.ast = ASTParser::new().parse(Lexer::new("{{A}} - {{B}}")).unwrap();
            snapshot(&mut cycle, dec!(101), dec!(99));
            assert!(!cycle.is_ready && cycle.active_lot.is_none());
            cycle
                .update_on_order_book(
                    "B@X",
                    &[(dec!(51), dec!(100))],
                    &[(dec!(49), dec!(100))],
                    true,
                    Utc::now(),
                )
                .unwrap();
            let lot = cycle.active_lot.as_ref().unwrap();
            assert_eq!(lot.legs.len(), 2);
            let buying = (direction == TradeDirection::Buy) == (kind == OrderKind::Open);
            assert_eq!(
                lot.legs["A@X"].side,
                if buying { Side::Buy } else { Side::Sell }
            );
            assert_eq!(
                lot.legs["B@X"].side,
                if buying { Side::Sell } else { Side::Buy }
            );
            assert_eq!(lot.legs["A@X"].qty, dec!(2));
            assert_eq!(lot.legs["B@X"].qty, dec!(3));
            assert!(lot.legs.values().all(|leg| leg.filled_qty.is_zero()
                && leg.order_qty == leg.qty
                && leg.order_filled_qty.is_zero()
                && leg.order_id.is_none()
                && leg.client_order_id.is_empty()
                && leg.accounted_trade_ids.is_empty()));
            assert!(!lot.is_completed());
            assert_eq!(order(&cycle, 1).filled_qty, Decimal::ZERO);
            assert!(cycle.is_event_needed && cycle.is_persistence_needed);
        }
    }
}

#[test]
fn assets_without_lots_use_mid_prices_but_are_not_execution_legs() {
    for (direction, next_ask, next_bid) in [
        (TradeDirection::Sell, dec!(51), dec!(47)),
        (TradeDirection::Buy, dec!(53), dec!(49)),
    ] {
        let mut cycle = cycle(direction, &[(1, OrderKind::Open, dec!(50))]);
        cycle.assets.insert(
            "B@X".into(),
            Asset {
                account_id: "test-account".into(),
                ticker: "B".into(),
                trade_ticker: "B@X".into(),
                step_size: Decimal::ONE,
                tick_size: dec!(0.01),
                tick_step_price_in_variation_margin_currency: None,
                synthetic_lot: None,
                is_active: true,
                schedule_intervals: cycle.assets["A@X"].schedule_intervals.clone(),
                order_book: None,
            },
        );
        cycle.ast = ASTParser::new().parse(Lexer::new("{{A}} - {{B}}")).unwrap();
        snapshot(&mut cycle, dec!(101), dec!(99));
        assert!(!cycle.is_ready);
        cycle
            .update_on_order_book(
                "B@X",
                &[(dec!(51), dec!(100))],
                &[(dec!(49), dec!(100))],
                true,
                Utc::now(),
            )
            .unwrap();
        assert!(cycle.is_ready && cycle.active_lot.is_none());
        assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Waiting);

        cycle
            .update_on_order_book(
                "B@X",
                &[(next_ask, dec!(100))],
                &[(next_bid, dec!(100))],
                true,
                Utc::now(),
            )
            .unwrap();
        assert_eq!(cycle.status, CycleStatus::Active);
        assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Executing);
        let lot = cycle.active_lot.as_ref().unwrap();
        assert_eq!(lot.legs.len(), 1);
        assert_eq!(lot.legs["A@X"].qty, dec!(2));
        assert!(!lot.legs.contains_key("B@X"));
    }
}

#[test]
fn no_lot_is_created_for_deltas_before_snapshot_stale_or_empty_books() {
    for (snapshot, asks, bids, timestamp) in [
        (
            false,
            vec![(dec!(105), dec!(100))],
            vec![(dec!(95), dec!(100))],
            Utc::now(),
        ),
        (
            true,
            vec![(dec!(105), dec!(100))],
            vec![(dec!(95), dec!(100))],
            Utc::now() - Duration::milliseconds(MAX_TIME_GAP_IN_MILLIS + 1),
        ),
        (true, vec![], vec![(dec!(95), dec!(100))], Utc::now()),
        (true, vec![(dec!(105), dec!(100))], vec![], Utc::now()),
    ] {
        let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
        cycle
            .update_on_order_book("A@X", &asks, &bids, snapshot, timestamp)
            .unwrap();
        assert!(!cycle.is_ready && cycle.active_lot.is_none());
        assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Waiting);
    }
}

#[test]
fn mid_price_overflow_fails_cycle_without_losing_the_active_lot() {
    let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
    snapshot(&mut cycle, dec!(105), dec!(95));
    let original_lot = serde_json::to_value(&cycle.active_lot).unwrap();
    let mut signal = cycle.assets["A@X"].clone();
    signal.ticker = "B".into();
    signal.trade_ticker = "B@X".into();
    signal.synthetic_lot = None;
    signal.order_book = None;
    cycle.assets.insert(signal.trade_ticker.clone(), signal);
    cycle.is_event_needed = false;
    cycle.is_persistence_needed = false;

    cycle
        .update_on_order_book(
            "B@X",
            &[(Decimal::MAX, Decimal::ONE)],
            &[(Decimal::MAX, Decimal::ONE)],
            true,
            Utc::now(),
        )
        .unwrap();

    assert_eq!(cycle.status, CycleStatus::Failed);
    assert!(!cycle.is_ready);
    assert!(cycle.is_event_needed && cycle.is_persistence_needed);
    assert_eq!(
        serde_json::to_value(&cycle.active_lot).unwrap(),
        original_lot
    );
}

#[test]
fn evaluation_errors_fail_cycle_without_returning_error_or_losing_active_lot() {
    for formula in ["{{A}} / 0", "{{missing}}"] {
        let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
        snapshot(&mut cycle, dec!(105), dec!(95));
        let original_lot = serde_json::to_value(&cycle.active_lot).unwrap();
        cycle.ast = ASTParser::new().parse(Lexer::new(formula)).unwrap();
        cycle.is_event_needed = false;
        cycle.is_persistence_needed = false;
        snapshot(&mut cycle, dec!(105), dec!(95));
        assert_eq!(cycle.status, CycleStatus::Failed);
        assert!(cycle.is_event_needed && cycle.is_persistence_needed);
        assert_eq!(
            serde_json::to_value(&cycle.active_lot).unwrap(),
            original_lot
        );
    }
}

// Order changes

#[test]
fn added_order_numbers_continue_each_kind_across_batches_and_keep_deleted_numbers() {
    let mut cycle = cycle(
        TradeDirection::Buy,
        &[
            (1, OrderKind::Open, dec!(90)),
            (2, OrderKind::Open, dec!(200)),
            (3, OrderKind::TakeProfit, dec!(110)),
            (4, OrderKind::StopLoss, dec!(120)),
        ],
    );
    let group_id = reference(&cycle, 1).group_id;
    let group = cycle.groups.get_mut(&group_id).unwrap();
    group.orders.get_mut(&Uuid::from_u128(1)).unwrap().number = Some(8);
    group.orders.get_mut(&Uuid::from_u128(3)).unwrap().number = Some(4);
    cycle.delete_order(group_id, Uuid::from_u128(1)).unwrap();
    let mut other_group = cycle.groups[&group_id].clone();
    other_group.id = Uuid::new_v4();
    for order in other_group.orders.values_mut() {
        order.number = Some(1_000);
    }
    cycle.groups.insert(other_group.id, other_group);

    let before = serde_json::to_value(&cycle).unwrap();
    assert!(
        cycle
            .add_orders(
                group_id,
                &[
                    OrderDescription {
                        order_kind: OrderKind::Open,
                        price: dec!(80),
                        qty: Decimal::ONE
                    },
                    OrderDescription {
                        order_kind: OrderKind::StopLoss,
                        price: dec!(70),
                        qty: dec!(999)
                    },
                ]
            )
            .is_err()
    );
    assert_eq!(serde_json::to_value(&cycle).unwrap(), before);

    let expected = [
        (OrderKind::Open, 101, 9),
        (OrderKind::TakeProfit, 102, 5),
        (OrderKind::Open, 103, 10),
        (OrderKind::TakeProfit, 104, 6),
        (OrderKind::StopLoss, 105, 1),
        (OrderKind::StopLoss, 106, 2),
    ];
    for batch in expected.chunks(3) {
        let descriptions: Vec<_> = batch
            .iter()
            .map(|(kind, price, _)| OrderDescription {
                order_kind: *kind,
                price: Decimal::from(*price),
                qty: Decimal::ONE,
            })
            .collect();
        cycle.add_orders(group_id, &descriptions).unwrap();
    }
    let group = &cycle.groups[&group_id];
    assert_eq!(
        group.orders[&Uuid::from_u128(1)].status,
        SyntheticOrderStatus::Deleted
    );
    assert_eq!(group.orders[&Uuid::from_u128(2)].number, None);
    for (kind, price, number) in expected {
        let order = group
            .orders
            .values()
            .find(|order| order.price == Decimal::from(price))
            .unwrap();
        assert_eq!(order.order_kind, kind);
        assert_eq!(order.number, Some(number));
    }
}

#[test]
fn next_choice_sees_added_updated_and_deleted_orders() {
    let mut cycle = cycle(
        TradeDirection::Sell,
        &[
            (1, OrderKind::Open, dec!(90)),
            (2, OrderKind::Open, dec!(200)),
        ],
    );
    let group_id = reference(&cycle, 1).group_id;
    assert_eq!(
        choose(&mut cycle, dec!(105), dec!(95)),
        Some(reference(&cycle, 1))
    );
    cycle
        .add_orders(
            group_id,
            &[OrderDescription {
                order_kind: OrderKind::Open,
                price: dec!(80),
                qty: Decimal::ONE,
            }],
        )
        .unwrap();
    let added = choose(&mut cycle, dec!(105), dec!(95)).unwrap();
    assert_eq!(
        cycle.groups[&group_id].orders[&added.synthetic_order_id].price,
        dec!(80)
    );
    set_status(added, &mut cycle, SyntheticOrderStatus::Waiting);

    let before = serde_json::to_value(&cycle).unwrap();
    assert!(
        cycle
            .update_order(
                group_id,
                added.synthetic_order_id,
                OrderDescription {
                    order_kind: OrderKind::Open,
                    price: dec!(70),
                    qty: Decimal::ZERO
                }
            )
            .is_err()
    );
    assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    assert_eq!(choose(&mut cycle, dec!(105), dec!(95)), Some(added));
    set_status(added, &mut cycle, SyntheticOrderStatus::Waiting);

    cycle
        .update_order(
            group_id,
            added.synthetic_order_id,
            OrderDescription {
                order_kind: OrderKind::Open,
                price: dec!(150),
                qty: Decimal::ONE,
            },
        )
        .unwrap();
    assert_eq!(
        choose(&mut cycle, dec!(105), dec!(95)),
        Some(reference(&cycle, 1))
    );
    cycle
        .delete_order(group_id, added.synthetic_order_id)
        .unwrap();
    assert_eq!(
        choose(&mut cycle, dec!(105), dec!(95)),
        Some(reference(&cycle, 1))
    );
}

#[test]
fn opening_limit_covers_adds_and_edits_across_groups() {
    let mut cycle = cycle(TradeDirection::Buy, &[(1, OrderKind::Open, dec!(100))]);
    let group_id = reference(&cycle, 1).group_id;
    let order_id = Uuid::from_u128(1);
    let mut other_group = cycle.groups[&group_id].clone();
    other_group.id = Uuid::new_v4();
    cycle.groups.insert(other_group.id, other_group);
    cycle.opening_qty_limit = dec!(21);

    let opening_order = |qty| OrderDescription {
        order_kind: OrderKind::Open,
        qty,
        price: dec!(90),
    };
    let before = serde_json::to_value(&cycle).unwrap();
    assert!(matches!(
        cycle.add_orders(group_id, &[opening_order(dec!(2))]),
        Err(CycleError::OpeningQtyLimitExceeded { .. })
    ));
    assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    assert!(matches!(
        cycle.update_order(group_id, order_id, opening_order(dec!(12))),
        Err(CycleError::OpeningQtyLimitExceeded { .. })
    ));
    assert_eq!(serde_json::to_value(&cycle).unwrap(), before);

    cycle
        .add_orders(group_id, &[opening_order(Decimal::ONE)])
        .unwrap();
    let added_order_id = *cycle.groups[&group_id]
        .orders
        .keys()
        .find(|id| **id != order_id)
        .unwrap();
    cycle.delete_order(group_id, added_order_id).unwrap();
    cycle
        .update_order(group_id, order_id, opening_order(dec!(11)))
        .unwrap();
    assert_eq!(cycle.groups[&group_id].opening_qty, dec!(11));
}

#[test]
fn orders_can_be_edited_only_while_waiting() {
    for status in [
        SyntheticOrderStatus::Waiting,
        SyntheticOrderStatus::Executing,
        SyntheticOrderStatus::Failed,
        SyntheticOrderStatus::Finished,
    ] {
        let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
        let reference = reference(&cycle, 1);
        set_status(reference, &mut cycle, status);
        assert!(cycle.active_lot.is_none());
        let before = serde_json::to_value(&cycle).unwrap();

        let result = cycle.update_order(
            reference.group_id,
            reference.synthetic_order_id,
            OrderDescription {
                order_kind: OrderKind::Open,
                price: dec!(80),
                qty: dec!(12),
            },
        );
        if status == SyntheticOrderStatus::Waiting {
            result.unwrap();
            assert_eq!(order(&cycle, 1).price, dec!(80));
            assert_eq!(order(&cycle, 1).qty, dec!(12));
            assert_eq!(cycle.groups[&reference.group_id].opening_qty, dec!(12));
        } else {
            let error = result.unwrap_err();
            assert!(matches!(
                error,
                CycleError::InvalidOrderStatus { order_id, status: actual }
                    if order_id == reference.synthetic_order_id && actual == status
            ));
            assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
        }
    }
}

#[test]
fn deleting_last_waiting_entry_finishes_a_closed_cycle_and_cancels_the_exit() {
    let mut cycle = cycle_with_final_closing_lot(TradeDirection::Sell, OrderKind::TakeProfit);
    let group_id = reference(&cycle, 1).group_id;
    cycle
        .add_orders(
            group_id,
            &[
                OrderDescription {
                    order_kind: OrderKind::Open,
                    price: dec!(100),
                    qty: Decimal::ONE,
                },
                OrderDescription {
                    order_kind: OrderKind::StopLoss,
                    price: dec!(100),
                    qty: Decimal::ONE,
                },
            ],
        )
        .unwrap();
    let group = &cycle.groups[&group_id];
    let entry_id = group
        .orders
        .values()
        .find(|order| {
            order.order_kind == OrderKind::Open && order.status == SyntheticOrderStatus::Waiting
        })
        .unwrap()
        .id;
    let exit_id = group
        .orders
        .values()
        .find(|order| order.order_kind == OrderKind::StopLoss)
        .unwrap()
        .id;
    apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
    apply_trade(&mut cycle, "trade-b", "B@X", dec!(3)).unwrap();
    assert_eq!(cycle.status, CycleStatus::Active);
    assert_eq!(
        cycle.groups[&group_id].orders[&exit_id].status,
        SyntheticOrderStatus::Waiting
    );
    cycle.is_ready = true;
    cycle.is_persistence_needed = false;
    cycle.is_event_needed = false;

    cycle.delete_order(group_id, entry_id).unwrap();

    assert_eq!(cycle.status, CycleStatus::Finished);
    assert!(!cycle.is_ready);
    assert!(cycle.active_lot.is_none());
    let group = &cycle.groups[&group_id];
    assert_eq!(
        group.orders[&entry_id].status,
        SyntheticOrderStatus::Deleted
    );
    assert_eq!(group.orders[&exit_id].status, SyntheticOrderStatus::Deleted);
    assert_eq!(group.stop_loss_qty, Decimal::ZERO);
    assert!(cycle.is_persistence_needed && cycle.is_event_needed);
}

#[test]
fn deleting_order_during_execution_allows_completion_on_the_final_trade() {
    let mut cycle = cycle_with_final_closing_lot(TradeDirection::Sell, OrderKind::TakeProfit);
    let group_id = reference(&cycle, 1).group_id;
    cycle
        .add_orders(
            group_id,
            &[OrderDescription {
                order_kind: OrderKind::StopLoss,
                price: dec!(100),
                qty: Decimal::ONE,
            }],
        )
        .unwrap();
    let order_id = cycle.groups[&group_id]
        .orders
        .values()
        .find(|order| order.order_kind == OrderKind::StopLoss)
        .unwrap()
        .id;

    cycle.delete_order(group_id, order_id).unwrap();
    assert_eq!(cycle.status, CycleStatus::Active);
    assert!(cycle.active_lot.is_some());
    apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
    apply_trade(&mut cycle, "trade-b", "B@X", dec!(3)).unwrap();

    assert_eq!(cycle.status, CycleStatus::Finished);
    assert!(!cycle.is_ready);
    assert!(cycle.active_lot.is_none());
}

#[test]
fn deleting_order_does_not_finish_cycle_with_another_unfinished_group() {
    for unclosed_position in [false, true] {
        let mut cycle = cycle_with_final_closing_lot(TradeDirection::Sell, OrderKind::TakeProfit);
        let group_id = reference(&cycle, 1).group_id;
        cycle
            .add_orders(
                group_id,
                &[OrderDescription {
                    order_kind: OrderKind::StopLoss,
                    price: dec!(100),
                    qty: Decimal::ONE,
                }],
            )
            .unwrap();
        let order_id = cycle.groups[&group_id]
            .orders
            .values()
            .find(|order| order.order_kind == OrderKind::StopLoss)
            .unwrap()
            .id;
        let mut other_cycle = self::cycle(TradeDirection::Sell, &[(3, OrderKind::Open, dec!(100))]);
        if unclosed_position {
            let group = other_cycle.groups.values_mut().next().unwrap();
            let opening_order = group.orders.get_mut(&Uuid::from_u128(3)).unwrap();
            opening_order.status = SyntheticOrderStatus::Finished;
            opening_order.filled_qty = opening_order.qty;
            group.opening_filled_qty = opening_order.filled_qty;
        }
        cycle.groups.extend(other_cycle.groups);
        apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
        apply_trade(&mut cycle, "trade-b", "B@X", dec!(3)).unwrap();
        assert_eq!(
            cycle.groups[&group_id].orders[&order_id].status,
            SyntheticOrderStatus::Waiting
        );

        cycle.delete_order(group_id, order_id).unwrap();

        assert_eq!(cycle.status, CycleStatus::Active);
        assert!(cycle.active_lot.is_none());
    }
}

#[test]
fn active_lot_order_cannot_be_edited_or_deleted() {
    let mut cycle = cycle(
        TradeDirection::Sell,
        &[
            (1, OrderKind::Open, dec!(90)),
            (2, OrderKind::Open, dec!(200)),
        ],
    );
    snapshot(&mut cycle, dec!(105), dec!(95));
    let reference = reference(&cycle, 1);
    let before = serde_json::to_value(&cycle).unwrap();
    assert!(
        cycle
            .delete_order(reference.group_id, reference.synthetic_order_id)
            .is_err()
    );
    assert!(
        cycle
            .update_order(
                reference.group_id,
                reference.synthetic_order_id,
                OrderDescription {
                    order_kind: OrderKind::Open,
                    price: dec!(80),
                    qty: dec!(10)
                }
            )
            .is_err()
    );
    assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
}

// Persistence and restart

#[test]
fn cycle_deserialization_requires_account_but_allows_missing_active_lot() {
    let mut cycle = cycle(
        TradeDirection::Sell,
        &[
            (1, OrderKind::Open, dec!(90)),
            (2, OrderKind::StopLoss, dec!(110)),
        ],
    );
    let selected = choose(&mut cycle, dec!(105), dec!(95));
    let mut saved = serde_json::to_value(&cycle).unwrap();
    saved.as_object_mut().unwrap().remove("active_lot");
    saved["assets"]["A@X"]
        .as_object_mut()
        .unwrap()
        .remove("tick_step_price_in_variation_margin_currency");
    let lot = saved["assets"]["A@X"]["synthetic_lot"]
        .as_object_mut()
        .unwrap();
    lot.remove("maker_fee");
    lot.remove("taker_fee");
    let mut restored: Cycle = serde_json::from_value(saved.clone()).unwrap();
    assert!(restored.active_lot.is_none());
    assert_eq!(restored.assets["A@X"].account_id, "test-account");
    assert_eq!(
        restored.assets["A@X"].tick_step_price_in_variation_margin_currency,
        None
    );
    let lot = restored.assets["A@X"].synthetic_lot.as_ref().unwrap();
    assert_eq!(lot.maker_fee.fix_per_unit, Decimal::ZERO);
    assert_eq!(lot.maker_fee.rate_per_unit, Decimal::ZERO);
    assert_eq!(lot.taker_fee.fix_per_unit, Decimal::ZERO);
    assert_eq!(lot.taker_fee.rate_per_unit, Decimal::ZERO);
    assert_eq!(choose(&mut restored, dec!(105), dec!(95)), selected);

    saved["assets"]["A@X"]
        .as_object_mut()
        .unwrap()
        .remove("account_id");
    let error = serde_json::from_value::<Cycle>(saved).unwrap_err();
    assert!(error.to_string().contains("missing field `account_id`"));
}

#[test]
fn active_lot_identifiers_and_accounted_trade_ids_survive_restart() {
    let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
    snapshot(&mut cycle, dec!(105), dec!(95));
    cycle
        .update_on_order_placed("A@X", "broker-order-1".into())
        .unwrap();
    let leg = cycle
        .active_lot
        .as_mut()
        .unwrap()
        .legs
        .get_mut("A@X")
        .unwrap();
    leg.filled_qty = Decimal::ONE;
    leg.order_filled_qty = Decimal::ONE;
    leg.accounted_trade_ids.insert("trade-1".into());
    let original = serde_json::to_value(&cycle.active_lot).unwrap();
    let mut restored: Cycle =
        serde_json::from_str(&serde_json::to_string(&cycle).unwrap()).unwrap();
    assert_eq!(restored.assets["A@X"].account_id, "test-account");
    assert!(restored.assets["A@X"].order_book.is_none());
    snapshot(&mut restored, dec!(105), dec!(95));
    assert_eq!(
        serde_json::to_value(&restored.active_lot).unwrap(),
        original
    );
    assert_eq!(order(&restored, 1).filled_qty, Decimal::ZERO);
}

#[test]
fn duplicate_trades_are_rejected_without_mutation_after_restart() {
    let mut cycle = trade_cycle(TradeDirection::Sell, OrderKind::Open);
    apply_trade(&mut cycle, "trade-a", "A@X", dec!(1)).unwrap();
    let before = serde_json::to_value(&cycle).unwrap();
    let mut cycle: Cycle = serde_json::from_value(before.clone()).unwrap();

    let error = apply_trade(&mut cycle, "trade-a", "A@X", dec!(1)).unwrap_err();

    assert!(matches!(
        error,
        CycleError::TradeAlreadyAccounted { trade_id } if trade_id == "trade-a"
    ));
    assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
}

// Broker order states and placement results

#[test]
fn placed_order_is_registered_on_its_leg_and_persisted() {
    let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
    snapshot(&mut cycle, dec!(105), dec!(95));
    let client_order_id = cycle.active_lot.as_ref().unwrap().legs["A@X"]
        .client_order_id
        .clone();
    cycle.is_persistence_needed = false;
    cycle.is_event_needed = false;

    cycle
        .update_on_order_placed("A@X", "broker-order-1".into())
        .unwrap();

    let leg = &cycle.active_lot.as_ref().unwrap().legs["A@X"];
    assert_eq!(leg.status, ExecutingLegStatus::Placed);
    assert_eq!(leg.order_id.as_deref(), Some("broker-order-1"));
    assert_eq!(leg.client_order_id, client_order_id);
    assert_eq!(leg.qty, dec!(2));
    assert_eq!(leg.filled_qty, Decimal::ZERO);
    assert_eq!(leg.order_qty, dec!(2));
    assert_eq!(leg.order_filled_qty, Decimal::ZERO);
    assert!(leg.accounted_trade_ids.is_empty());
    assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Executing);
    assert_eq!(order(&cycle, 1).filled_qty, Decimal::ZERO);
    assert_eq!(cycle.status, CycleStatus::Active);
    assert!(cycle.is_persistence_needed && cycle.is_event_needed);
}

#[test]
fn canceled_and_expired_orders_prepare_a_new_order_for_the_remaining_quantity() {
    for status in [OrderStatus::Canceled, OrderStatus::Expired] {
        for filled in [Decimal::ZERO, Decimal::ONE, dec!(2)] {
            let mut cycle = trade_cycle(TradeDirection::Sell, OrderKind::Open);
            if !filled.is_zero() {
                apply_trade(&mut cycle, "trade-a", "A@X", filled).unwrap();
            }
            // Restored nonempty client IDs are cleared for a replacement order.
            cycle
                .active_lot
                .as_mut()
                .unwrap()
                .legs
                .get_mut("A@X")
                .unwrap()
                .client_order_id = "previous-client-id".into();
            let lot = cycle.active_lot.as_ref().unwrap();
            let previous = lot.legs["A@X"].clone();
            let sibling = serde_json::to_value(&lot.legs["B@X"]).unwrap();
            let groups = serde_json::to_value(&cycle.groups).unwrap();
            cycle.is_persistence_needed = false;
            cycle.is_event_needed = false;

            apply_order_state(&mut cycle, "A@X", "broker-A@X", status).unwrap();

            let lot = cycle.active_lot.as_ref().unwrap();
            let leg = &lot.legs["A@X"];
            assert_eq!(leg.side, previous.side);
            assert_eq!(leg.qty, dec!(2));
            assert_eq!(leg.filled_qty, filled);
            assert_eq!(leg.order_qty, dec!(2) - filled);
            assert_eq!(leg.order_filled_qty, Decimal::ZERO);
            assert!(leg.client_order_id.is_empty());
            assert!(leg.order_id.is_none());
            assert_eq!(leg.status, ExecutingLegStatus::New);
            assert_eq!(leg.accounted_trade_ids, previous.accounted_trade_ids);
            assert_eq!(serde_json::to_value(&lot.legs["B@X"]).unwrap(), sibling);
            assert_eq!(serde_json::to_value(&cycle.groups).unwrap(), groups);
            assert_eq!(cycle.status, CycleStatus::Active);
            assert!(cycle.is_persistence_needed && cycle.is_event_needed);
        }
    }
}

#[test]
fn repeated_replacements_preserve_total_fills_and_complete_exactly_one_lot() {
    let mut cycle = trade_cycle(TradeDirection::Sell, OrderKind::Open);
    cycle
        .assets
        .get_mut("B@X")
        .unwrap()
        .synthetic_lot
        .as_mut()
        .unwrap()
        .taker_fee
        .fix_per_unit = Decimal::ONE;
    apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
    let mut broker_order_id = "broker-B@X".to_owned();
    for (index, status) in [OrderStatus::Canceled, OrderStatus::Expired]
        .into_iter()
        .enumerate()
    {
        cycle
            .update_on_trade(
                format!("trade-b-{index}"),
                "B@X".into(),
                dec!(100) + Decimal::from(index),
                Decimal::ONE,
                Utc::now(),
                broker_order_id.clone(),
            )
            .unwrap();
        let leg = &cycle.active_lot.as_ref().unwrap().legs["B@X"];
        assert_eq!(leg.order_filled_qty, Decimal::ONE);
        assert_eq!(leg.filled_qty, Decimal::from(index + 1));

        apply_order_state(&mut cycle, "B@X", &broker_order_id, status).unwrap();
        let leg = &cycle.active_lot.as_ref().unwrap().legs["B@X"];
        assert_eq!(leg.qty, dec!(3));
        assert_eq!(leg.filled_qty, Decimal::from(index + 1));
        assert_eq!(leg.order_qty, Decimal::from(2 - index));
        assert_eq!(leg.order_filled_qty, Decimal::ZERO);
        assert_eq!(leg.accounted_trade_ids.len(), index + 1);
        assert!(leg.client_order_id.is_empty());
        assert_eq!(order(&cycle, 1).filled_qty, Decimal::ZERO);

        let before = serde_json::to_value(&cycle).unwrap();
        assert!(apply_order_state(&mut cycle, "B@X", &broker_order_id, status).is_err());
        assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
        broker_order_id = format!("replacement-b-{index}");
        cycle
            .update_on_order_placed("B@X", broker_order_id.clone())
            .unwrap();
    }

    let previous = cycle.active_lot.as_ref().unwrap().legs["B@X"].clone();
    let saved = serde_json::to_value(&cycle).unwrap();
    let mut cycle: Cycle = serde_json::from_value(saved).unwrap();
    let restored = &cycle.active_lot.as_ref().unwrap().legs["B@X"];
    assert_eq!(restored.qty, dec!(3));
    assert_eq!(restored.filled_qty, dec!(2));
    assert_eq!(restored.order_qty, Decimal::ONE);
    assert_eq!(restored.order_filled_qty, Decimal::ZERO);
    assert_eq!(restored.client_order_id, previous.client_order_id);
    assert_eq!(restored.order_id, previous.order_id);
    assert_eq!(restored.side, previous.side);
    assert_eq!(restored.status, ExecutingLegStatus::Placed);
    assert_eq!(restored.accounted_trade_ids, previous.accounted_trade_ids);
    cycle
        .update_on_trade(
            "trade-b-final".into(),
            "B@X".into(),
            dec!(103),
            Decimal::ONE,
            Utc::now(),
            broker_order_id,
        )
        .unwrap();

    assert!(cycle.active_lot.is_none());
    assert_eq!(order(&cycle, 1).filled_qty, Decimal::ONE);
    assert_eq!(order(&cycle, 1).filled_amount, Some(dec!(-104)));
    assert_eq!(order(&cycle, 1).fill_fees, Some(dec!(3)));
    assert_eq!(cycle.open_pnl, None);
    snapshot(&mut cycle, dec!(105), dec!(98));
    cycle
        .update_on_order_book(
            "B@X",
            &[(dec!(101), Decimal::ONE)],
            &[(dec!(99), Decimal::ONE)],
            true,
            Utc::now(),
        )
        .unwrap();
    let group = cycle.groups.values().next().unwrap();
    assert_eq!(group.opening_filled_qty, Decimal::ONE);
    assert_eq!(group.open_pnl, Some(dec!(-23)));
    assert_eq!(cycle.open_pnl, group.open_pnl);
    assert_eq!(cycle.status, CycleStatus::Active);
}

#[test]
fn other_order_states_do_not_replace_a_placed_leg() {
    for status in [
        OrderStatus::New,
        OrderStatus::PartiallyFilled,
        OrderStatus::Filled,
        OrderStatus::PendingCancel,
    ] {
        let mut cycle = trade_cycle(TradeDirection::Sell, OrderKind::Open);
        cycle.is_persistence_needed = false;
        cycle.is_event_needed = false;
        let before = serde_json::to_value(&cycle).unwrap();

        apply_order_state(&mut cycle, "A@X", "broker-A@X", status).unwrap();

        assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    }
}

#[test]
fn terminal_order_errors_fail_execution_without_resetting_fills_or_identifiers() {
    for status in [
        OrderStatus::Rejected,
        OrderStatus::Failed,
        OrderStatus::DeniedByBroker,
        OrderStatus::RejectedByExchange,
    ] {
        for kind in [OrderKind::Open, OrderKind::TakeProfit, OrderKind::StopLoss] {
            for filled in [Decimal::ZERO, Decimal::ONE, dec!(2)] {
                let mut cycle = trade_cycle(TradeDirection::Sell, kind);
                if !filled.is_zero() {
                    apply_trade(&mut cycle, "trade-a", "A@X", filled).unwrap();
                }
                let reference = reference(&cycle, 1);
                let lot = cycle.active_lot.as_ref().unwrap();
                let mut expected_leg = lot.legs["A@X"].clone();
                expected_leg.status = ExecutingLegStatus::Failed;
                let sibling = serde_json::to_value(&lot.legs["B@X"]).unwrap();
                let mut expected_groups = cycle.groups.clone();
                expected_groups
                    .get_mut(&reference.group_id)
                    .unwrap()
                    .orders
                    .get_mut(&reference.synthetic_order_id)
                    .unwrap()
                    .status = SyntheticOrderStatus::Failed;
                cycle.is_persistence_needed = false;
                cycle.is_event_needed = false;

                apply_order_state(&mut cycle, "A@X", "broker-A@X", status).unwrap();

                assert_eq!(cycle.status, CycleStatus::Failed);
                let lot = cycle.active_lot.as_ref().unwrap();
                assert_eq!(
                    serde_json::to_value(&lot.legs["A@X"]).unwrap(),
                    serde_json::to_value(expected_leg).unwrap()
                );
                assert_eq!(serde_json::to_value(&lot.legs["B@X"]).unwrap(), sibling);
                assert_eq!(
                    serde_json::to_value(&cycle.groups).unwrap(),
                    serde_json::to_value(expected_groups).unwrap()
                );
                assert!(cycle.is_persistence_needed && cycle.is_event_needed);
            }
        }
    }
}

#[test]
fn failed_order_state_validates_references_before_mutation() {
    for invalid in ["group", "order", "lot", "ticker", "order id", "inactive"] {
        let mut cycle = trade_cycle(TradeDirection::Sell, OrderKind::Open);
        let reference = reference(&cycle, 1);
        match invalid {
            "group" => {
                cycle.groups.remove(&reference.group_id);
            }
            "order" => {
                cycle
                    .groups
                    .get_mut(&reference.group_id)
                    .unwrap()
                    .orders
                    .remove(&reference.synthetic_order_id);
            }
            "lot" => cycle.active_lot = None,
            "inactive" => cycle.status = CycleStatus::Failed,
            _ => {}
        }
        let before = serde_json::to_value(&cycle).unwrap();
        let ticker = if invalid == "ticker" {
            "unknown@X"
        } else {
            "A@X"
        };
        let order_id = if invalid == "order id" {
            "other-order"
        } else {
            "broker-A@X"
        };

        assert!(apply_order_state(&mut cycle, ticker, order_id, OrderStatus::Failed).is_err());
        assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    }
}

#[test]
fn canceled_and_expired_orders_only_replace_placed_legs() {
    for leg_status in [ExecutingLegStatus::New, ExecutingLegStatus::Failed] {
        for status in [OrderStatus::Canceled, OrderStatus::Expired] {
            let mut cycle = trade_cycle(TradeDirection::Sell, OrderKind::Open);
            cycle
                .active_lot
                .as_mut()
                .unwrap()
                .legs
                .get_mut("A@X")
                .unwrap()
                .status = leg_status;
            let before = serde_json::to_value(&cycle).unwrap();

            apply_order_state(&mut cycle, "A@X", "broker-A@X", status).unwrap();

            assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
        }
    }
}

#[test]
fn order_states_validate_cycle_lot_ticker_and_order_id_before_mutation() {
    for invalid in [
        "failed",
        "finished",
        "lot",
        "ticker",
        "order id",
        "missing order id",
    ] {
        let mut cycle = trade_cycle(TradeDirection::Sell, OrderKind::Open);
        match invalid {
            "failed" => cycle.status = CycleStatus::Failed,
            "finished" => cycle.status = CycleStatus::Finished,
            "lot" => cycle.active_lot = None,
            "missing order id" => {
                cycle
                    .active_lot
                    .as_mut()
                    .unwrap()
                    .legs
                    .get_mut("A@X")
                    .unwrap()
                    .order_id = None
            }
            _ => {}
        }
        let trade_ticker = if invalid == "ticker" {
            "unknown@X"
        } else {
            "A@X"
        };
        let order_id = if invalid == "order id" {
            "another-order"
        } else {
            "broker-A@X"
        };
        let before = serde_json::to_value(&cycle).unwrap();

        assert!(
            cycle
                .update_on_order_state(
                    order_id.into(),
                    OrderStatus::Canceled,
                    AccountOrderDescription {
                        account_id: "test-account".into(),
                        trade_ticker: trade_ticker.into()
                    },
                    Utc::now()
                )
                .is_err()
        );
        assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    }
}

#[test]
fn placement_failure_fails_leg_its_order_and_cycle_and_keeps_other_legs() {
    let mut cycle = cycle(
        TradeDirection::Sell,
        &[
            (1, OrderKind::Open, dec!(90)),
            (2, OrderKind::Open, dec!(200)),
        ],
    );
    snapshot(&mut cycle, dec!(105), dec!(95));
    let lot = cycle.active_lot.as_mut().unwrap();
    let mut sibling = lot.legs["A@X"].clone();
    sibling.client_order_id = "client-order-b".into();
    sibling.order_id = Some("broker-order-b".into());
    sibling.status = ExecutingLegStatus::Placed;
    sibling.filled_qty = Decimal::ONE;
    sibling.accounted_trade_ids.insert("trade-b-1".into());
    let sibling_before = serde_json::to_value(&sibling).unwrap();
    lot.legs.insert("B@X".into(), sibling);
    cycle.is_persistence_needed = false;
    cycle.is_event_needed = false;

    cycle.update_on_order_placement_failed("A@X").unwrap();

    assert_eq!(cycle.status, CycleStatus::Failed);
    assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Failed);
    assert_eq!(order(&cycle, 1).filled_qty, Decimal::ZERO);
    assert_eq!(order(&cycle, 2).status, SyntheticOrderStatus::Waiting);
    let lot = cycle.active_lot.as_ref().unwrap();
    assert_eq!(lot.legs["A@X"].status, ExecutingLegStatus::Failed);
    assert!(lot.legs["A@X"].order_id.is_none());
    assert_eq!(
        serde_json::to_value(&lot.legs["B@X"]).unwrap(),
        sibling_before
    );
    assert!(cycle.is_persistence_needed && cycle.is_event_needed);
}

#[test]
fn placement_updates_reject_finished_cycles_and_success_in_failed_cycles() {
    for (status, failed) in [
        (CycleStatus::Failed, false),
        (CycleStatus::Finished, false),
        (CycleStatus::Finished, true),
    ] {
        let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
        snapshot(&mut cycle, dec!(105), dec!(95));
        cycle.status = status;
        let before = serde_json::to_value(&cycle).unwrap();

        let result = if failed {
            cycle.update_on_order_placement_failed("A@X")
        } else {
            cycle.update_on_order_placed("A@X", "broker-order-1".into())
        };

        assert!(matches!(
            result.unwrap_err(),
            CycleError::InvalidCycleStatus { status: actual } if actual == status
        ));
        assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    }
}

#[test]
fn remaining_failed_placements_are_recorded_after_another_leg_failed() {
    let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
    snapshot(&mut cycle, dec!(105), dec!(95));
    let lot = cycle.active_lot.as_mut().unwrap();
    for ticker in ["B@X", "C@X"] {
        let mut leg = lot.legs["A@X"].clone();
        leg.client_order_id = format!("client-order-{ticker}");
        lot.legs.insert(ticker.into(), leg);
    }

    cycle.update_on_order_placement_failed("A@X").unwrap();
    assert_eq!(cycle.status, CycleStatus::Failed);
    let before = serde_json::to_value(&cycle).unwrap();
    let error = cycle
        .update_on_order_placed("B@X", "broker-order-b".into())
        .unwrap_err();
    assert!(matches!(
        error,
        CycleError::InvalidCycleStatus {
            status: CycleStatus::Failed
        }
    ));
    assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    cycle.update_on_order_placement_failed("C@X").unwrap();

    let lot = cycle.active_lot.as_ref().unwrap();
    assert_eq!(lot.legs["A@X"].status, ExecutingLegStatus::Failed);
    assert_eq!(lot.legs["B@X"].status, ExecutingLegStatus::New);
    assert!(lot.legs["B@X"].order_id.is_none());
    assert_eq!(lot.legs["C@X"].status, ExecutingLegStatus::Failed);
    assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Failed);
    assert_eq!(cycle.status, CycleStatus::Failed);
    assert!(cycle.is_persistence_needed && cycle.is_event_needed);
}

#[test]
fn placement_updates_require_a_new_leg_and_do_not_overwrite_previous_results() {
    for status in [ExecutingLegStatus::Placed, ExecutingLegStatus::Failed] {
        for failed in [false, true] {
            let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
            snapshot(&mut cycle, dec!(105), dec!(95));
            let leg = cycle
                .active_lot
                .as_mut()
                .unwrap()
                .legs
                .get_mut("A@X")
                .unwrap();
            leg.status = status;
            if status == ExecutingLegStatus::Placed {
                leg.order_id = Some("original-broker-order".into());
            }
            let before = serde_json::to_value(&cycle).unwrap();

            let result = if failed {
                cycle.update_on_order_placement_failed("A@X")
            } else {
                cycle.update_on_order_placed("A@X", "another-broker-order".into())
            };

            let error = result.unwrap_err();
            assert!(matches!(
                error,
                CycleError::InvalidLegStatus { trade_ticker, status: actual }
                    if trade_ticker == "A@X" && actual == status
            ));
            assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
        }
    }
}

#[test]
fn placement_updates_reject_missing_lots_and_unknown_legs() {
    for missing_lot in [false, true] {
        for failed in [false, true] {
            let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
            if !missing_lot {
                snapshot(&mut cycle, dec!(105), dec!(95));
            }
            let before = serde_json::to_value(&cycle).unwrap();
            let ticker = if missing_lot { "A@X" } else { "unknown@X" };

            let result = if failed {
                cycle.update_on_order_placement_failed(ticker)
            } else {
                cycle.update_on_order_placed(ticker, "broker-order-1".into())
            };

            assert!(result.is_err());
            assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
        }
    }
}

#[test]
fn placement_failure_validates_parent_references_before_changing_statuses() {
    for missing_group in [false, true] {
        let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
        snapshot(&mut cycle, dec!(105), dec!(95));
        let reference = reference(&cycle, 1);
        if missing_group {
            cycle.groups.remove(&reference.group_id);
        } else {
            cycle
                .groups
                .get_mut(&reference.group_id)
                .unwrap()
                .orders
                .remove(&reference.synthetic_order_id);
        }
        let before = serde_json::to_value(&cycle).unwrap();

        assert!(cycle.update_on_order_placement_failed("A@X").is_err());
        assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    }
}

// Trade accounting and cycle completion

#[test]
fn trade_fills_legs_before_accounting_for_one_synthetic_lot() {
    for direction in [TradeDirection::Buy, TradeDirection::Sell] {
        for kind in [OrderKind::Open, OrderKind::TakeProfit, OrderKind::StopLoss] {
            let mut cycle = trade_cycle(direction, kind);
            let group_id = reference(&cycle, 1).group_id;
            let group = cycle.groups.get_mut(&group_id).unwrap();
            group.opening_filled_qty = dec!(5);
            group.take_profit_filled_qty = dec!(2);
            group.stop_loss_filled_qty = dec!(1);

            for (trade_id, ticker, size) in [
                ("trade-a-1", "A@X", dec!(1)),
                ("trade-b-1", "B@X", dec!(1)),
                ("trade-a-2", "A@X", dec!(1)),
            ] {
                cycle.is_persistence_needed = false;
                cycle.is_event_needed = false;
                apply_trade(&mut cycle, trade_id, ticker, size).unwrap();

                assert_eq!(order(&cycle, 1).filled_qty, Decimal::ZERO);
                assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Executing);
                let group = &cycle.groups[&group_id];
                assert_eq!(group.opening_filled_qty, dec!(5));
                assert_eq!(group.take_profit_filled_qty, dec!(2));
                assert_eq!(group.stop_loss_filled_qty, dec!(1));
                let leg = &cycle.active_lot.as_ref().unwrap().legs[ticker];
                assert!(leg.accounted_trade_ids.contains(trade_id));
                assert!(cycle.is_persistence_needed && cycle.is_event_needed);
            }
            let lot = cycle.active_lot.as_ref().unwrap();
            assert_eq!(lot.legs["A@X"].filled_qty, dec!(2));
            assert_eq!(lot.legs["A@X"].accounted_trade_ids.len(), 2);
            assert_eq!(lot.legs["B@X"].filled_qty, dec!(1));

            cycle.is_persistence_needed = false;
            cycle.is_event_needed = false;
            apply_trade(&mut cycle, "trade-b-2", "B@X", dec!(2)).unwrap();

            assert!(cycle.active_lot.is_none());
            assert_eq!(order(&cycle, 1).filled_qty, Decimal::ONE);
            assert_eq!(order(&cycle, 1).status, SyntheticOrderStatus::Executing);
            let group = &cycle.groups[&group_id];
            assert_eq!(
                group.opening_filled_qty,
                if kind == OrderKind::Open {
                    dec!(6)
                } else {
                    dec!(5)
                }
            );
            assert_eq!(
                group.take_profit_filled_qty,
                if kind == OrderKind::TakeProfit {
                    dec!(3)
                } else {
                    dec!(2)
                }
            );
            assert_eq!(
                group.stop_loss_filled_qty,
                if kind == OrderKind::StopLoss {
                    dec!(2)
                } else {
                    dec!(1)
                }
            );
            assert_eq!(cycle.status, CycleStatus::Active);
            assert!(cycle.is_persistence_needed && cycle.is_event_needed);
        }
    }
}

#[test]
fn completed_lots_update_average_spreads_and_reprice_group_pnl_after_new_opening() {
    let mut trading = asset("A", true, dec!(2));
    trading.tick_size = dec!(0.5);
    trading.tick_step_price_in_variation_margin_currency = Some(dec!(2.5));
    trading.synthetic_lot.as_mut().unwrap().taker_fee = Fee {
        fix_per_unit: Decimal::ONE,
        rate_per_unit: dec!(0.02),
    };
    let mut signal = asset("B", false, Decimal::ONE);
    signal.synthetic_lot = None;
    let mut cycle = Cycle::create(
        Uuid::new_v4(),
        Uuid::new_v4(),
        "Average prices",
        TradeDirection::Buy,
        "{{A}} * {{A}} - {{B}}",
        dec!(10),
        &[trading, signal],
        &[
            OrderDescription {
                order_kind: OrderKind::Open,
                price: dec!(192),
                qty: dec!(2),
            },
            OrderDescription {
                order_kind: OrderKind::TakeProfit,
                price: dec!(500),
                qty: Decimal::ONE,
            },
            OrderDescription {
                order_kind: OrderKind::StopLoss,
                price: Decimal::ZERO,
                qty: Decimal::ONE,
            },
        ],
    )
    .unwrap();
    let group_id = *cycle.groups.keys().next().unwrap();
    let open_id = cycle.groups[&group_id]
        .orders
        .values()
        .find(|order| order.order_kind == OrderKind::Open)
        .unwrap()
        .id;
    let book = |cycle: &mut Cycle, ticker: &str, bid, ask| {
        cycle
            .update_on_order_book(
                ticker,
                &[(ask, dec!(10))],
                &[(bid, dec!(10))],
                true,
                Utc::now(),
            )
            .unwrap();
    };
    let place = |cycle: &mut Cycle, id: &str| {
        assert_eq!(cycle.active_lot.as_ref().unwrap().legs.len(), 1);
        cycle.update_on_order_placed("A@X", id.into()).unwrap();
    };
    let fill = |cycle: &mut Cycle, order_id: &str, trade_id: &str, price, size| {
        cycle
            .update_on_trade(
                trade_id.into(),
                "A@X".into(),
                price,
                size,
                Utc::now(),
                order_id.into(),
            )
            .unwrap();
    };

    book(&mut cycle, "B@X", Decimal::ONE, dec!(3));
    book(&mut cycle, "A@X", dec!(9), dec!(11));
    place(&mut cycle, "open-first");
    fill(&mut cycle, "open-first", "fill-1", dec!(10), Decimal::ONE);
    assert_eq!(
        cycle.groups[&group_id].orders[&open_id].avg_fill_spread,
        None
    );
    assert_eq!(cycle.open_pnl, Some(Decimal::ZERO));

    book(&mut cycle, "B@X", dec!(3), dec!(5));
    fill(&mut cycle, "open-first", "fill-2", dec!(12), Decimal::ONE);
    let order = &cycle.groups[&group_id].orders[&open_id];
    assert_eq!(order.avg_fill_spread, Some(dec!(117)));
    assert_eq!(order.filled_amount, Some(dec!(110)));
    assert_eq!(order.fill_fees, Some(dec!(4.2)));
    assert_eq!(cycle.open_pnl, Some(dec!(-28)));

    book(&mut cycle, "A@X", dec!(24), dec!(26));
    place(&mut cycle, "take-profit");
    fill(&mut cycle, "take-profit", "fill-3", dec!(24), dec!(2));
    assert_eq!(cycle.open_pnl, Some(Decimal::ZERO));
    assert_eq!(cycle.closed_pnl, Some(dec!(119)));

    book(&mut cycle, "A@X", dec!(12), dec!(14));
    place(&mut cycle, "open-second");
    fill(&mut cycle, "open-second", "fill-4", dec!(14), dec!(2));
    let group = &cycle.groups[&group_id];
    let order = &group.orders[&open_id];
    assert_eq!(order.avg_fill_spread, Some(dec!(154.5)));
    assert_eq!(order.filled_amount, Some(dec!(250)));
    assert_eq!(order.fill_fees, Some(dec!(9)));
    assert_eq!(group.open_pnl, Some(dec!(-13.9)));
    assert_eq!(group.closed_pnl, Some(dec!(103.7)));
    assert_eq!(cycle.open_pnl, group.open_pnl);
    assert_eq!(cycle.closed_pnl, group.closed_pnl);

    book(&mut cycle, "A@X", dec!(13), dec!(15));
    assert_eq!(cycle.open_pnl, Some(dec!(-4.1)));
    assert_eq!(cycle.closed_pnl, Some(dec!(103.7)));

    book(&mut cycle, "A@X", Decimal::ONE, dec!(2));
    place(&mut cycle, "stop-loss");
    fill(&mut cycle, "stop-loss", "fill-5", Decimal::ONE, dec!(2));
    assert_eq!(cycle.status, CycleStatus::Finished);
    assert_eq!(cycle.open_pnl, Some(Decimal::ZERO));
    assert_eq!(cycle.closed_pnl, Some(dec!(-18)));
}

#[test]
fn final_trade_finishes_the_order_without_removing_it_or_starting_another_lot() {
    for kind in [OrderKind::Open, OrderKind::TakeProfit, OrderKind::StopLoss] {
        let mut cycle = trade_cycle(TradeDirection::Sell, kind);
        let reference = reference(&cycle, 1);
        let order = cycle
            .groups
            .get_mut(&reference.group_id)
            .unwrap()
            .orders
            .get_mut(&reference.synthetic_order_id)
            .unwrap();
        order.filled_qty = order.qty - Decimal::ONE;

        apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
        apply_trade(&mut cycle, "trade-b", "B@X", dec!(3)).unwrap();

        assert!(cycle.active_lot.is_none());
        let order = &cycle.groups[&reference.group_id].orders[&reference.synthetic_order_id];
        assert_eq!(order.filled_qty, order.qty);
        assert_eq!(order.status, SyntheticOrderStatus::Finished);
        snapshot(&mut cycle, dec!(100), dec!(100));
        assert!(cycle.active_lot.is_none());
    }
}

#[test]
fn final_closing_lot_finishes_cycle_when_every_group_is_closed() {
    for direction in [TradeDirection::Buy, TradeDirection::Sell] {
        for kind in [OrderKind::TakeProfit, OrderKind::StopLoss] {
            let mut cycle = cycle_with_final_closing_lot(direction, kind);
            let mut closed_group = cycle.groups.values().next().unwrap().clone();
            closed_group.id = Uuid::new_v4();
            for order in closed_group.orders.values_mut() {
                order.filled_qty = order.qty;
                order.status = SyntheticOrderStatus::Finished;
                if order.order_kind != OrderKind::Open {
                    order.order_kind = if kind == OrderKind::TakeProfit {
                        OrderKind::StopLoss
                    } else {
                        OrderKind::TakeProfit
                    };
                }
            }
            match kind {
                OrderKind::TakeProfit => {
                    closed_group.take_profit_qty = Decimal::ZERO;
                    closed_group.take_profit_filled_qty = Decimal::ZERO;
                    closed_group.stop_loss_qty = dec!(10);
                    closed_group.stop_loss_filled_qty = dec!(10);
                }
                OrderKind::StopLoss => {
                    closed_group.stop_loss_qty = Decimal::ZERO;
                    closed_group.stop_loss_filled_qty = Decimal::ZERO;
                    closed_group.take_profit_qty = dec!(10);
                    closed_group.take_profit_filled_qty = dec!(10);
                }
                OrderKind::Open => unreachable!(),
            }
            cycle.groups.insert(closed_group.id, closed_group);

            apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
            assert_eq!(cycle.status, CycleStatus::Active);
            assert!(cycle.active_lot.is_some());

            cycle.is_persistence_needed = false;
            cycle.is_event_needed = false;
            apply_trade(&mut cycle, "trade-b", "B@X", dec!(3)).unwrap();

            assert_eq!(cycle.status, CycleStatus::Finished);
            assert!(!cycle.is_ready);
            assert!(cycle.active_lot.is_none());
            assert!(cycle.groups.values().all(|group| {
                group
                    .orders
                    .values()
                    .all(|order| order.status == SyntheticOrderStatus::Finished)
            }));
            assert!(cycle.is_persistence_needed && cycle.is_event_needed);
        }
    }
}

#[test]
fn final_stop_loss_cancels_the_take_profit_remainder() {
    for filled in [Decimal::ZERO, dec!(2)] {
        let mut cycle = cycle_with_final_closing_lot(TradeDirection::Buy, OrderKind::StopLoss);
        let stop_loss = reference(&cycle, 1);
        cycle
            .add_orders(
                stop_loss.group_id,
                &[OrderDescription {
                    order_kind: OrderKind::TakeProfit,
                    price: dec!(110),
                    qty: dec!(3),
                }],
            )
            .unwrap();
        let group = cycle.groups.get_mut(&stop_loss.group_id).unwrap();
        group.stop_loss_filled_qty -= filled;
        let stop_loss_order = group.orders.get_mut(&stop_loss.synthetic_order_id).unwrap();
        stop_loss_order.filled_qty -= filled;
        group.take_profit_filled_qty = filled;
        let take_profit = group
            .orders
            .values_mut()
            .find(|order| order.order_kind == OrderKind::TakeProfit)
            .unwrap();
        take_profit.filled_qty = filled;
        take_profit.avg_fill_spread = (!filled.is_zero()).then_some(dec!(110));
        take_profit.filled_amount = Some(filled * dec!(110));
        take_profit.fill_fees = Some(filled);
        let mut expected_take_profit = take_profit.clone();
        expected_take_profit.status = SyntheticOrderStatus::Deleted;

        apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
        apply_trade(&mut cycle, "trade-b", "B@X", dec!(3)).unwrap();

        assert_eq!(cycle.status, CycleStatus::Finished);
        assert!(!cycle.is_ready);
        assert!(cycle.active_lot.is_none());
        let stop_loss_order = order(&cycle, 1);
        assert_eq!(stop_loss_order.filled_qty, dec!(10) - filled);
        let expected_status = if filled.is_zero() {
            SyntheticOrderStatus::Finished
        } else {
            SyntheticOrderStatus::Deleted
        };
        assert_eq!(stop_loss_order.status, expected_status);
        let group = &cycle.groups[&stop_loss.group_id];
        assert_eq!(group.take_profit_qty, filled);
        assert_eq!(group.take_profit_filled_qty, filled);
        assert_eq!(group.stop_loss_qty, dec!(10) - filled);
        assert_eq!(
            serde_json::to_value(&group.orders[&expected_take_profit.id]).unwrap(),
            serde_json::to_value(expected_take_profit).unwrap()
        );
        assert_eq!(cycle.open_pnl, Some(Decimal::ZERO));
        assert_eq!(cycle.closed_pnl, Some(dec!(-100) + filled * dec!(109)));
    }
}

#[test]
fn unfinished_orders_prevent_cycle_completion_even_when_group_quantities_match() {
    for (kind, status) in [
        (OrderKind::Open, SyntheticOrderStatus::Waiting),
        (OrderKind::Open, SyntheticOrderStatus::Executing),
        (OrderKind::Open, SyntheticOrderStatus::Failed),
        (OrderKind::StopLoss, SyntheticOrderStatus::Failed),
    ] {
        let mut cycle = cycle_with_final_closing_lot(TradeDirection::Sell, OrderKind::TakeProfit);
        let group = cycle.groups.values_mut().next().unwrap();
        let id = Uuid::from_u128(3);
        group.orders.insert(
            id,
            Order {
                id,
                number: None,
                order_kind: kind,
                qty: Decimal::ONE,
                price: dec!(100),
                status,
                filled_qty: Decimal::ZERO,
                avg_fill_spread: None,
                filled_amount: Some(Decimal::ZERO),
                fill_fees: Some(Decimal::ZERO),
            },
        );
        match kind {
            OrderKind::Open => group.opening_qty += Decimal::ONE,
            OrderKind::StopLoss => group.stop_loss_qty += Decimal::ONE,
            OrderKind::TakeProfit => unreachable!(),
        }

        apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
        apply_trade(&mut cycle, "trade-b", "B@X", dec!(3)).unwrap();

        assert_eq!(cycle.status, CycleStatus::Active);
        assert!(cycle.active_lot.is_none());
        let group = cycle.groups.values().next().unwrap();
        assert_eq!(group.opening_filled_qty, group.take_profit_filled_qty);
        assert_eq!(group.orders[&id].status, status);
    }
}

#[test]
fn another_group_with_unclosed_opening_fills_prevents_cycle_completion() {
    let mut cycle = cycle_with_final_closing_lot(TradeDirection::Sell, OrderKind::TakeProfit);
    let mut open_group = cycle.groups.values().next().unwrap().clone();
    open_group.id = Uuid::new_v4();
    open_group
        .orders
        .retain(|_, order| order.order_kind == OrderKind::Open);
    open_group.take_profit_qty = Decimal::ZERO;
    open_group.take_profit_filled_qty = Decimal::ZERO;
    let open_group_id = open_group.id;
    cycle.groups.insert(open_group.id, open_group);

    apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
    apply_trade(&mut cycle, "trade-b", "B@X", dec!(3)).unwrap();

    assert_eq!(cycle.status, CycleStatus::Active);
    assert!(cycle.active_lot.is_none());
    let group = &cycle.groups[&open_group_id];
    assert!(
        group
            .orders
            .values()
            .all(|order| order.status == SyntheticOrderStatus::Finished)
    );
    assert_eq!(group.opening_filled_qty, dec!(10));
    assert_eq!(group.take_profit_filled_qty, Decimal::ZERO);
    assert_eq!(group.stop_loss_filled_qty, Decimal::ZERO);
}

#[test]
fn finished_orders_require_opening_quantity_to_match_total_closed_quantity() {
    for (opened, take_profit, stop_loss, expected_status) in [
        (11, 10, 0, CycleStatus::Active),
        (10, 6, 4, CycleStatus::Finished),
        (10, 10, 0, CycleStatus::Finished),
        (10, 4, 5, CycleStatus::Active),
    ] {
        let mut cycle = cycle_with_final_closing_lot(TradeDirection::Sell, OrderKind::TakeProfit);
        let group = cycle.groups.values_mut().next().unwrap();
        group.opening_qty = Decimal::from(opened);
        group.opening_filled_qty = Decimal::from(opened);
        group.take_profit_qty = Decimal::from(take_profit);
        group.take_profit_filled_qty = Decimal::from(take_profit - 1);
        group.stop_loss_qty = Decimal::from(stop_loss);
        group.stop_loss_filled_qty = Decimal::from(stop_loss);
        for order in group.orders.values_mut() {
            match order.order_kind {
                OrderKind::Open => {
                    order.qty = group.opening_qty;
                    order.filled_qty = group.opening_filled_qty;
                }
                OrderKind::TakeProfit => {
                    order.qty = group.take_profit_qty;
                    order.filled_qty = group.take_profit_filled_qty;
                }
                OrderKind::StopLoss => unreachable!(),
            }
        }
        if stop_loss > 0 {
            let id = Uuid::from_u128(3);
            group.orders.insert(
                id,
                Order {
                    id,
                    number: None,
                    order_kind: OrderKind::StopLoss,
                    qty: Decimal::from(stop_loss),
                    price: dec!(100),
                    status: SyntheticOrderStatus::Finished,
                    filled_qty: Decimal::from(stop_loss),
                    avg_fill_spread: None,
                    filled_amount: Some(Decimal::ZERO),
                    fill_fees: Some(Decimal::ZERO),
                },
            );
        }

        apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).unwrap();
        apply_trade(&mut cycle, "trade-b", "B@X", dec!(3)).unwrap();

        assert_eq!(cycle.status, expected_status);
        assert!(cycle.active_lot.is_none());
        assert!(cycle.groups.values().all(|group| {
            group
                .orders
                .values()
                .all(|order| order.status == SyntheticOrderStatus::Finished)
        }));
    }
}

#[test]
fn trades_require_an_active_cycle_without_partial_mutation() {
    for status in [CycleStatus::Failed, CycleStatus::Finished] {
        let mut cycle = trade_cycle(TradeDirection::Sell, OrderKind::Open);
        cycle.status = status;
        let before = serde_json::to_value(&cycle).unwrap();

        let error = apply_trade(&mut cycle, "trade-a", "A@X", dec!(1)).unwrap_err();

        assert!(matches!(
            error,
            CycleError::InvalidCycleStatus { status: actual } if actual == status
        ));
        assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    }
}

#[test]
fn trades_require_an_active_lot_matching_ticker_and_order_id() {
    for invalid in [
        "missing lot",
        "unknown ticker",
        "missing order id",
        "wrong order id",
    ] {
        let mut cycle = trade_cycle(TradeDirection::Sell, OrderKind::Open);
        let ticker = if invalid == "unknown ticker" {
            "unknown@X"
        } else {
            "A@X"
        };
        match invalid {
            "missing lot" => cycle.active_lot = None,
            "missing order id" => {
                cycle
                    .active_lot
                    .as_mut()
                    .unwrap()
                    .legs
                    .get_mut("A@X")
                    .unwrap()
                    .order_id = None
            }
            "wrong order id" => {
                cycle
                    .active_lot
                    .as_mut()
                    .unwrap()
                    .legs
                    .get_mut("A@X")
                    .unwrap()
                    .order_id = Some("another-order".into())
            }
            _ => {}
        }
        let before = serde_json::to_value(&cycle).unwrap();

        assert!(apply_trade(&mut cycle, "trade-a", ticker, dec!(1)).is_err());
        assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    }
}

#[test]
fn trades_validate_parent_references_before_accounting_for_fills() {
    for missing_group in [false, true] {
        let mut cycle = trade_cycle(TradeDirection::Sell, OrderKind::Open);
        let reference = reference(&cycle, 1);
        if missing_group {
            cycle.groups.remove(&reference.group_id);
        } else {
            cycle
                .groups
                .get_mut(&reference.group_id)
                .unwrap()
                .orders
                .remove(&reference.synthetic_order_id);
        }
        let before = serde_json::to_value(&cycle).unwrap();

        assert!(apply_trade(&mut cycle, "trade-a", "A@X", dec!(2)).is_err());
        assert_eq!(serde_json::to_value(&cycle).unwrap(), before);
    }
}

#[test]
fn lot_is_complete_only_when_every_leg_is_fully_filled() {
    let mut cycle = cycle(TradeDirection::Sell, &[(1, OrderKind::Open, dec!(90))]);
    snapshot(&mut cycle, dec!(105), dec!(95));
    let lot = cycle.active_lot.as_mut().unwrap();
    lot.legs.insert(
        "B@X".into(),
        ExecutingLeg {
            side: Side::Buy,
            qty: dec!(3),
            filled_qty: Decimal::ZERO,
            spread_weighted_price_sum: Some(Decimal::ZERO),
            filled_amount: Some(Decimal::ZERO),
            fill_fees: Some(Decimal::ZERO),
            order_qty: dec!(3),
            order_filled_qty: Decimal::ZERO,
            client_order_id: String::new(),
            order_id: None,
            accounted_trade_ids: HashSet::new(),
            status: ExecutingLegStatus::New,
        },
    );
    assert!(!lot.is_completed());
    lot.legs.get_mut("A@X").unwrap().filled_qty = dec!(2);
    assert!(!lot.is_completed());
    lot.legs.get_mut("B@X").unwrap().filled_qty = dec!(3);
    assert!(lot.is_completed());
    lot.legs.clear();
    assert!(!lot.is_completed());
}

// Fixtures

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OrderRef {
    group_id: Uuid,
    synthetic_order_id: Uuid,
}

fn set_status(reference: OrderRef, cycle: &mut Cycle, status: SyntheticOrderStatus) {
    cycle
        .groups
        .get_mut(&reference.group_id)
        .unwrap()
        .orders
        .get_mut(&reference.synthetic_order_id)
        .unwrap()
        .status = status;
}

// Exercise a fresh choice with no currently executing order.
fn choose(cycle: &mut Cycle, spread_buy: Decimal, spread_sell: Decimal) -> Option<OrderRef> {
    for group in cycle.groups.values_mut() {
        for order in group.orders.values_mut() {
            if order.status == SyntheticOrderStatus::Executing {
                order.status = SyntheticOrderStatus::Waiting;
            }
        }
    }
    cycle.select_order_for_execution(spread_buy, spread_sell);
    let mut selected = None;
    for (&group_id, group) in &cycle.groups {
        for order in group
            .orders
            .values()
            .filter(|order| order.status == SyntheticOrderStatus::Executing)
        {
            assert!(
                selected.is_none(),
                "multiple synthetic orders are executing"
            );
            selected = Some(OrderRef {
                group_id,
                synthetic_order_id: order.id,
            });
        }
    }
    selected
}

fn asset(ticker: &str, is_direct: bool, size: Decimal) -> AssetDescription {
    let now = Utc::now();
    AssetDescription {
        account_id: "test-account".into(),
        ticker: ticker.into(),
        trade_ticker: format!("{ticker}@X"),
        step_size: Decimal::ONE,
        tick_size: dec!(0.01),
        tick_step_price_in_variation_margin_currency: None,
        synthetic_lot: Some(SyntheticLot {
            size,
            is_direct,
            maker_fee: Fee::default(),
            taker_fee: Fee::default(),
        }),
        is_active: true,
        schedule_intervals: vec![ScheduleInterval {
            r#type: "CORE_TRADING".into(),
            start_time: now - Duration::days(1),
            end_time: now + Duration::days(1),
        }],
    }
}

fn cycle(direction: TradeDirection, orders: &[(u128, OrderKind, Decimal)]) -> Cycle {
    let mut cycle = Cycle::create(
        Uuid::new_v4(),
        Uuid::new_v4(),
        "Test cycle",
        direction,
        "{{A}}",
        dec!(1000),
        &[asset("A", true, dec!(2))],
        &[OrderDescription {
            order_kind: OrderKind::Open,
            price: dec!(100),
            qty: dec!(10),
        }],
    )
    .unwrap();
    let group = cycle.groups.values_mut().next().unwrap();
    group.orders = orders
        .iter()
        .map(|(id, kind, price)| {
            let id = Uuid::from_u128(*id);
            (
                id,
                Order {
                    id,
                    number: None,
                    order_kind: *kind,
                    price: *price,
                    qty: dec!(10),
                    filled_qty: Decimal::ZERO,
                    avg_fill_spread: None,
                    filled_amount: Some(Decimal::ZERO),
                    fill_fees: Some(Decimal::ZERO),
                    status: SyntheticOrderStatus::Waiting,
                },
            )
        })
        .collect();
    group.opening_qty = group
        .orders
        .values()
        .filter(|o| o.order_kind == OrderKind::Open)
        .map(|o| o.qty)
        .sum();
    group.take_profit_qty = group
        .orders
        .values()
        .filter(|o| o.order_kind == OrderKind::TakeProfit)
        .map(|o| o.qty)
        .sum();
    group.stop_loss_qty = group
        .orders
        .values()
        .filter(|o| o.order_kind == OrderKind::StopLoss)
        .map(|o| o.qty)
        .sum();
    cycle
}

fn reference(cycle: &Cycle, id: u128) -> OrderRef {
    let id = Uuid::from_u128(id);
    let group_id = *cycle
        .groups
        .iter()
        .find(|(_, group)| group.orders.contains_key(&id))
        .unwrap()
        .0;
    OrderRef {
        group_id,
        synthetic_order_id: id,
    }
}

fn order(cycle: &Cycle, id: u128) -> &Order {
    let reference = reference(cycle, id);
    &cycle.groups[&reference.group_id].orders[&reference.synthetic_order_id]
}

fn opening_fills(cycle: &mut Cycle, qty: Decimal) {
    for group in cycle.groups.values_mut() {
        group.opening_filled_qty = qty;
    }
}

fn snapshot(cycle: &mut Cycle, ask: Decimal, bid: Decimal) {
    cycle
        .update_on_order_book(
            "A@X",
            &[(ask, dec!(100))],
            &[(bid, dec!(100))],
            true,
            Utc::now(),
        )
        .unwrap();
}

// Simulate lot completion to isolate the subsequent order-book update.
fn release_lot(cycle: &mut Cycle) {
    let lot = cycle.active_lot.take().unwrap();
    let group = cycle.groups.get_mut(&lot.group_id).unwrap();
    let order = group.orders.get_mut(&lot.synthetic_order_id).unwrap();
    order.filled_qty += Decimal::ONE;
    match order.order_kind {
        OrderKind::Open => group.opening_filled_qty += Decimal::ONE,
        OrderKind::TakeProfit => group.take_profit_filled_qty += Decimal::ONE,
        OrderKind::StopLoss => group.stop_loss_filled_qty += Decimal::ONE,
    }
}

fn apply_order_state(
    cycle: &mut Cycle,
    ticker: &str,
    order_id: &str,
    status: OrderStatus,
) -> Result<(), CycleError> {
    let account_id = cycle
        .assets
        .get(ticker)
        .map(|asset| asset.account_id.clone())
        .unwrap_or_default();
    cycle.update_on_order_state(
        order_id.into(),
        status,
        AccountOrderDescription {
            account_id,
            trade_ticker: ticker.into(),
        },
        Utc::now(),
    )
}

fn cycle_with_final_closing_lot(direction: TradeDirection, kind: OrderKind) -> Cycle {
    let mut cycle = trade_cycle(direction, kind);
    let group = cycle.groups.values_mut().next().unwrap();
    let order = group.orders.get_mut(&Uuid::from_u128(1)).unwrap();
    order.filled_qty = dec!(9);
    match kind {
        OrderKind::TakeProfit => group.take_profit_filled_qty = dec!(9),
        OrderKind::StopLoss => group.stop_loss_filled_qty = dec!(9),
        OrderKind::Open => unreachable!(),
    }
    let id = Uuid::from_u128(2);
    group.orders.insert(
        id,
        Order {
            id,
            number: None,
            order_kind: OrderKind::Open,
            qty: dec!(10),
            price: dec!(100),
            status: SyntheticOrderStatus::Finished,
            filled_qty: dec!(10),
            avg_fill_spread: None,
            filled_amount: Some(Decimal::ZERO),
            fill_fees: Some(Decimal::ZERO),
        },
    );
    group.opening_qty = dec!(10);
    cycle
}

fn trade_cycle(direction: TradeDirection, kind: OrderKind) -> Cycle {
    let mut cycle = cycle(direction, &[(1, kind, dec!(100))]);
    if kind != OrderKind::Open {
        opening_fills(&mut cycle, dec!(10));
    }
    cycle.assets.insert(
        "B@X".into(),
        Asset {
            account_id: "test-account".into(),
            ticker: "B".into(),
            trade_ticker: "B@X".into(),
            step_size: Decimal::ONE,
            tick_size: dec!(0.01),
            tick_step_price_in_variation_margin_currency: None,
            synthetic_lot: Some(SyntheticLot {
                size: dec!(3),
                is_direct: false,
                maker_fee: Fee {
                    fix_per_unit: Decimal::ZERO,
                    rate_per_unit: Decimal::ZERO,
                },
                taker_fee: Fee {
                    fix_per_unit: Decimal::ZERO,
                    rate_per_unit: Decimal::ZERO,
                },
            }),
            is_active: true,
            schedule_intervals: cycle.assets["A@X"].schedule_intervals.clone(),
            order_book: None,
        },
    );
    snapshot(&mut cycle, dec!(100), dec!(100));
    cycle
        .update_on_order_book(
            "B@X",
            &[(dec!(100), dec!(100))],
            &[(dec!(100), dec!(100))],
            true,
            Utc::now(),
        )
        .unwrap();
    for ticker in ["A@X", "B@X"] {
        cycle
            .update_on_order_placed(ticker, format!("broker-{ticker}"))
            .unwrap();
    }
    cycle
}

fn apply_trade(
    cycle: &mut Cycle,
    trade_id: &str,
    ticker: &str,
    size: Decimal,
) -> Result<(), CycleError> {
    cycle.update_on_trade(
        trade_id.into(),
        ticker.into(),
        dec!(100),
        size,
        Utc::now(),
        format!("broker-{ticker}"),
    )
}

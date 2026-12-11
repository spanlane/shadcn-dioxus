use std::collections::BTreeSet;

use super::*;

fn sample_viewport(scroll_top: f64, client_height: f64, scroll_height: f64) -> ViewportMetrics {
    ViewportMetrics::new(0.0, client_height, client_height, scroll_height, scroll_top)
}

fn sample_items(count: usize, item_height: f64, scroll_top: f64) -> Vec<ItemGeometry> {
    (0..count)
        .map(|index| {
            let doc_top = (index as f64) * item_height;
            let top = doc_top - scroll_top;
            ItemGeometry::keyed((index + 1) as u64, top, item_height)
                .with_message_id(format!("m{index}"))
        })
        .collect()
}

#[test]
fn geometry_content_bottom_and_scrollable_edges() {
    let padding = BlockPadding::new(10.0, 20.0);
    let viewport = sample_viewport(0.0, 200.0, 530.0);
    let items = vec![
        ItemGeometry::keyed(1, 10.0, 100.0).with_message_id("m1"),
        ItemGeometry::keyed(2, 110.0, 400.0).with_message_id("m2"),
    ];

    assert_eq!(content_bottom(&items, &viewport, padding), 530.0);
    let scrollable = compute_scrollable(&items, &viewport, padding, DEFAULT_SCROLL_EDGE_THRESHOLD);
    assert_eq!(scrollable, MessageScrollerScrollable::new(false, true));
    assert_eq!(scrollable.to_data_attr(), Some("end"));

    let mid_viewport = sample_viewport(100.0, 200.0, 530.0);
    let mid_items = vec![
        ItemGeometry::keyed(1, -90.0, 100.0).with_message_id("m1"),
        ItemGeometry::keyed(2, 10.0, 400.0).with_message_id("m2"),
    ];
    let mid_scrollable = compute_scrollable(
        &mid_items,
        &mid_viewport,
        padding,
        DEFAULT_SCROLL_EDGE_THRESHOLD,
    );
    assert_eq!(mid_scrollable, MessageScrollerScrollable::new(true, true));
    assert_eq!(mid_scrollable.to_data_attr(), Some("start end"));

    let bottom_viewport = sample_viewport(330.0, 200.0, 530.0);
    let bottom_items = vec![
        ItemGeometry::keyed(1, -320.0, 100.0).with_message_id("m1"),
        ItemGeometry::keyed(2, -220.0, 400.0).with_message_id("m2"),
    ];
    let bottom_scrollable = compute_scrollable(
        &bottom_items,
        &bottom_viewport,
        padding,
        DEFAULT_SCROLL_EDGE_THRESHOLD,
    );
    assert_eq!(
        bottom_scrollable,
        MessageScrollerScrollable::new(true, false)
    );
    assert_eq!(bottom_scrollable.to_data_attr(), Some("start"));
}

#[test]
fn geometry_element_scroll_top_alignments() {
    let viewport = sample_viewport(100.0, 300.0, 1000.0);
    let padding = BlockPadding::new(16.0, 24.0);
    let item = ItemGeometry::keyed(3, 150.0, 80.0).with_message_id("m3");

    assert_eq!(
        element_scroll_top(&item, &viewport, padding, ScrollAlign::Start, 10.0),
        250.0 - 16.0 - 10.0
    );
    assert_eq!(
        element_scroll_top(&item, &viewport, padding, ScrollAlign::End, 10.0),
        250.0 - 300.0 + 80.0 + 24.0 + 10.0
    );
    assert_eq!(
        element_scroll_top(&item, &viewport, padding, ScrollAlign::Center, 0.0),
        250.0 - 16.0 - 90.0
    );
    assert_eq!(
        element_scroll_top(&item, &viewport, padding, ScrollAlign::Nearest, 0.0),
        100.0
    );
    let above = ItemGeometry::keyed(1, -50.0, 40.0);
    assert_eq!(
        element_scroll_top(&above, &viewport, padding, ScrollAlign::Nearest, 5.0),
        50.0 - 16.0 - 5.0
    );
}

#[test]
fn geometry_visibility_and_anchor_selectors() {
    let viewport = sample_viewport(0.0, 300.0, 800.0);
    let items = vec![
        ItemGeometry::keyed(1, 0.0, 50.0)
            .with_message_id("a1")
            .with_scroll_anchor(true),
        ItemGeometry::keyed(2, 60.0, 80.0)
            .with_message_id("a2")
            .with_scroll_anchor(true),
        ItemGeometry::keyed(3, 150.0, 100.0).with_message_id("m3"),
        ItemGeometry::keyed(4, 320.0, 100.0)
            .with_message_id("a4")
            .with_scroll_anchor(true),
    ];

    let vis = compute_visibility_state(&items, &viewport, 0.0, 64.0, None);
    assert_eq!(vis.current_anchor_id.as_deref(), Some("a2"));
    assert_eq!(vis.visible_message_ids, vec!["a2", "m3"]);

    let mut observed = BTreeSet::new();
    observed.insert(String::from("m3"));
    let obs_vis = compute_visibility_state(&items, &viewport, 0.0, 64.0, Some(&observed));
    assert_eq!(obs_vis.current_anchor_id.as_deref(), Some("a2"));
    assert_eq!(obs_vis.visible_message_ids, vec!["m3"]);
}

#[test]
fn default_scroll_position_start_does_not_pend_scroll() {
    let start_state =
        MessageScrollerState::new().with_default_scroll_position(Some(DefaultScrollPosition::Start));
    assert!(!start_state.is_pending_default_scroll());
    assert_eq!(start_state.root_attrs().data_pending_scroll(), None);
    assert_eq!(start_state.viewport_attrs().data_pending_scroll(), None);

    let none_state = MessageScrollerState::new().with_default_scroll_position(None);
    assert!(!none_state.is_pending_default_scroll());
    assert_eq!(none_state.root_attrs().data_pending_scroll(), None);

    let end_state =
        MessageScrollerState::new().with_default_scroll_position(Some(DefaultScrollPosition::End));
    assert!(end_state.is_pending_default_scroll());
    assert_eq!(end_state.root_attrs().data_pending_scroll(), Some(""));

    let last_anchor_state = MessageScrollerState::new()
        .with_default_scroll_position(Some(DefaultScrollPosition::LastAnchor));
    assert!(last_anchor_state.is_pending_default_scroll());
    assert_eq!(
        last_anchor_state.viewport_attrs().data_pending_scroll(),
        Some("")
    );
}

#[test]
fn state_scroll_anchor_tail_spacer_and_resize_handoff() {
    let mut state = MessageScrollerState::new().with_auto_scroll(true);
    let vp_initial = sample_viewport(0.0, 300.0, 600.0);
    let initial_items = sample_items(6, 100.0, 0.0);

    let cmds = state.handle_content_change(&initial_items, &vp_initial, BlockPadding::ZERO);
    assert_eq!(state.mode(), MessageScrollerMode::FollowingBottom);
    assert!(!state.is_pending_default_scroll());
    assert!(cmds.iter().any(|c| matches!(
        c,
        MessageScrollerCommand::ScrollTo {
            top,
            autoscrolling: true,
            ..
        } if (*top - 300.0).abs() < 0.01
    )));
    assert_eq!(cmds.last(), Some(&MessageScrollerCommand::CapturePrependAnchor));

    let vp_at_end = sample_viewport(300.0, 300.0, 700.0);
    let mut items_with_anchor = sample_items(6, 100.0, 300.0);
    items_with_anchor.push(
        ItemGeometry::keyed(7, 300.0, 100.0)
            .with_message_id("turn-2")
            .with_scroll_anchor(true),
    );
    let anchor_cmds = state.handle_content_change(&items_with_anchor, &vp_at_end, BlockPadding::ZERO);
    assert_eq!(state.mode(), MessageScrollerMode::AnchoredToMessage);
    assert_eq!(state.anchored_item_key(), Some(ItemKey(7)));
    assert_eq!(state.anchored_message_id(), Some("turn-2"));
    assert!(state.spacer_height() > 0.0);
    assert!(anchor_cmds.iter().any(
        |c| matches!(c, MessageScrollerCommand::SetTailSpacerHeight { height } if *height > 0.0)
    ));

    let vp_grown = sample_viewport(536.0, 300.0, 1100.0);
    let mut grown_items = sample_items(6, 100.0, 536.0);
    grown_items.push(
        ItemGeometry::keyed(7, 64.0, 100.0)
            .with_message_id("turn-2")
            .with_scroll_anchor(true),
    );
    grown_items.push(ItemGeometry::keyed(8, 164.0, 400.0).with_message_id("reply-2"));
    let resize_cmds = state.handle_resize(&grown_items, &vp_grown, BlockPadding::ZERO);
    assert_eq!(state.spacer_height(), 0.0);
    assert_eq!(state.mode(), MessageScrollerMode::FollowingBottom);
    assert!(resize_cmds.iter().any(|c| matches!(
        c,
        MessageScrollerCommand::ScrollTo {
            autoscrolling: true,
            ..
        }
    )));
}

#[test]
fn message_id_none_scroll_anchor_anchors_once_and_does_not_stick_on_resize() {
    let mut state = MessageScrollerState::new().with_auto_scroll(true);
    let vp_initial = sample_viewport(0.0, 300.0, 600.0);
    let initial_items = sample_items(6, 100.0, 0.0);
    state.handle_content_change(&initial_items, &vp_initial, BlockPadding::ZERO);

    // Append an anchor item WITHOUT a message_id (message_id: None).
    let vp_at_end = sample_viewport(300.0, 300.0, 700.0);
    let mut items_with_anon_anchor = sample_items(6, 100.0, 300.0);
    items_with_anon_anchor.push(ItemGeometry::keyed(10, 300.0, 100.0).with_scroll_anchor(true));
    let anchor_cmds =
        state.handle_content_change(&items_with_anon_anchor, &vp_at_end, BlockPadding::ZERO);
    assert_eq!(state.mode(), MessageScrollerMode::AnchoredToMessage);
    assert_eq!(state.anchored_item_key(), Some(ItemKey(10)));
    assert_eq!(state.anchored_message_id(), None);
    assert!(anchor_cmds.iter().any(|c| matches!(c, MessageScrollerCommand::ScrollTo { .. })));

    // Same-length content update must NOT re-anchor the same ItemKey(10) in a loop.
    let same_len_cmds =
        state.handle_content_change(&items_with_anon_anchor, &vp_at_end, BlockPadding::ZERO);
    assert!(
        !same_len_cmds
            .iter()
            .any(|c| matches!(c, MessageScrollerCommand::ScrollTo { .. })),
        "already-handled message_id=None anchor must not re-trigger ScrollTo"
    );

    // Growing reply shrinks spacer to 0 -> handle_resize hands off to FollowingBottom via ItemKey(10).
    let vp_grown = sample_viewport(536.0, 300.0, 1100.0);
    let mut grown_items = sample_items(6, 100.0, 536.0);
    grown_items.push(ItemGeometry::keyed(10, 64.0, 100.0).with_scroll_anchor(true));
    grown_items.push(ItemGeometry::keyed(11, 164.0, 400.0));
    state.handle_resize(&grown_items, &vp_grown, BlockPadding::ZERO);
    assert_eq!(state.spacer_height(), 0.0);
    assert_eq!(state.mode(), MessageScrollerMode::FollowingBottom);
}

#[test]
fn state_prepend_restore_and_pending_scroll_to_message_with_post_command_capture() {
    let mut state = MessageScrollerState::new();
    let vp = sample_viewport(0.0, 300.0, 300.0);

    // Queue scroll_to_message while empty.
    let queued = state.scroll_to_message(
        "async-m2",
        &[],
        &vp,
        BlockPadding::ZERO,
        ScrollOptions::new(),
    );
    assert!(queued.is_some());
    assert!(state.pending_scroll_to_message().is_some());

    // Content arrives with async-m2 -> flushes pending jump and emits CapturePrependAnchor at end.
    let items = vec![
        ItemGeometry::keyed(1, 0.0, 120.0).with_message_id("async-m1"),
        ItemGeometry::keyed(2, 120.0, 120.0).with_message_id("async-m2"),
    ];
    let flush_cmds = state.handle_content_change(&items, &vp, BlockPadding::ZERO);
    assert!(state.pending_scroll_to_message().is_none());
    assert_eq!(state.mode(), MessageScrollerMode::SettlingJump);
    assert!(flush_cmds.iter().any(|c| matches!(
        c,
        MessageScrollerCommand::ScrollTo { top, .. } if (*top - 120.0).abs() < 0.01
    )));
    assert_eq!(
        flush_cmds.last(),
        Some(&MessageScrollerCommand::CapturePrependAnchor)
    );

    // Runtime executes CapturePrependAnchor using post-command DOM geometry.
    state.capture_prepend_anchor(&items, &vp);
    assert_eq!(
        state.prepend_anchor().map(|a| a.item_key),
        Some(ItemKey(1))
    );

    // Prepend an older message without message_id shifting ItemKey(1) down by 80px.
    let prepended_items = vec![
        ItemGeometry::keyed(0, 0.0, 80.0),
        ItemGeometry::keyed(1, 80.0, 120.0).with_message_id("async-m1"),
        ItemGeometry::keyed(2, 200.0, 120.0).with_message_id("async-m2"),
    ];
    let prepend_cmds = state.handle_content_change(&prepended_items, &vp, BlockPadding::ZERO);
    assert!(prepend_cmds.iter().any(|c| matches!(
        c,
        MessageScrollerCommand::AdjustScrollTop { delta } if (*delta - 80.0).abs() < 0.01
    )));
}

#[test]
fn prepend_detection_works_when_first_item_has_no_message_id() {
    let mut state = MessageScrollerState::new()
        .with_default_scroll_position(Some(DefaultScrollPosition::Start));
    let vp = sample_viewport(0.0, 300.0, 400.0);

    let initial = vec![
        ItemGeometry::keyed(10, 0.0, 100.0),
        ItemGeometry::keyed(11, 100.0, 100.0),
    ];
    state.handle_content_change(&initial, &vp, BlockPadding::ZERO);
    state.capture_prepend_anchor(&initial, &vp);
    assert_eq!(
        state.prepend_anchor().map(|a| a.item_key),
        Some(ItemKey(10))
    );

    let prepended = vec![
        ItemGeometry::keyed(9, 0.0, 90.0),
        ItemGeometry::keyed(10, 90.0, 100.0),
        ItemGeometry::keyed(11, 190.0, 100.0),
    ];
    let cmds = state.handle_content_change(&prepended, &vp, BlockPadding::ZERO);
    assert!(cmds.iter().any(|c| matches!(
        c,
        MessageScrollerCommand::AdjustScrollTop { delta } if (*delta - 90.0).abs() < 0.01
    )));
}

#[test]
fn unclamped_target_top_avoids_spurious_tail_spacer() {
    let mut state = MessageScrollerState::new()
        .with_default_scroll_position(Some(DefaultScrollPosition::Start))
        .with_scroll_previous_item_peek(64.0);
    let vp = sample_viewport(0.0, 300.0, 320.0);
    // Item at top=10, total content bottom=320.
    // raw_target_top = 10 - 64 = -54.0.
    // tail_spacer_height with unclamped -54.0 -> -54 + 300 - 320 = -74 -> 0.0.
    // If clamped to 0.0 first -> 0 + 300 - 320 = -20 -> 0.0, so let's make content bottom=280:
    // raw_target_top = -54.0 -> -54 + 300 - 280 = -34 -> 0.0!
    // Clamped 0.0 would have yielded 0 + 300 - 280 = 20.0 (spurious spacer)!
    let items = vec![
        ItemGeometry::keyed(1, 10.0, 100.0).with_scroll_anchor(true),
        ItemGeometry::keyed(2, 110.0, 170.0),
    ];
    state.handle_content_change(&[items[0].clone()], &vp, BlockPadding::ZERO);
    let cmds = state.handle_content_change(&items, &vp, BlockPadding::ZERO);
    assert_eq!(state.spacer_height(), 0.0);
    for cmd in cmds {
        if let MessageScrollerCommand::ScrollTo { top, .. } = cmd {
            assert!(top >= 0.0, "ScrollTo top must be clamped >= 0.0");
        }
    }
}

#[test]
fn scroll_to_end_subtracts_cleared_spacer_syncs_autoscrolling_and_emits_commit_state() {
    let mut state = MessageScrollerState::new().with_auto_scroll(true);
    let vp_initial = sample_viewport(0.0, 300.0, 600.0);
    let initial = sample_items(6, 100.0, 0.0);
    state.handle_content_change(&initial, &vp_initial, BlockPadding::ZERO);

    // Anchor a new turn so a tail spacer is created.
    let vp_at_end = sample_viewport(300.0, 300.0, 700.0);
    let mut with_anchor = sample_items(6, 100.0, 300.0);
    with_anchor.push(
        ItemGeometry::keyed(7, 300.0, 100.0)
            .with_message_id("turn-2")
            .with_scroll_anchor(true),
    );
    state.handle_content_change(&with_anchor, &vp_at_end, BlockPadding::ZERO);
    let spacer = state.spacer_height();
    assert!(spacer > 0.0);

    // Viewport scroll_height includes the active spacer (700 + spacer).
    // scroll_to_end clears the spacer and must compute target from 700 - 300 = 400 (not 400 + spacer).
    let vp_with_spacer = sample_viewport(200.0, 300.0, 700.0 + spacer);
    let end_cmds = state.scroll_to_end(&vp_with_spacer, ScrollOptions::new());
    assert_eq!(state.spacer_height(), 0.0);
    assert!(state.is_autoscrolling());
    assert!(end_cmds.iter().any(|c| matches!(
        c,
        MessageScrollerCommand::ScrollTo {
            top,
            autoscrolling: true,
            ..
        } if (*top - 400.0).abs() < 0.01
    )));
    assert!(end_cmds.contains(&MessageScrollerCommand::CommitState));

    // When already at target, autoscrolling is false both on state and in ScrollTo.
    let vp_already_at_end = sample_viewport(400.0, 300.0, 700.0);
    let noop_end_cmds = state.scroll_to_end(&vp_already_at_end, ScrollOptions::new());
    assert!(!state.is_autoscrolling());
    assert!(noop_end_cmds.iter().any(|c| matches!(
        c,
        MessageScrollerCommand::ScrollTo {
            top,
            autoscrolling: false,
            ..
        } if (*top - 400.0).abs() < 0.01
    )));
    assert!(noop_end_cmds.contains(&MessageScrollerCommand::CommitState));

    let start_cmds = state.scroll_to_start(ScrollOptions::new());
    assert!(start_cmds.contains(&MessageScrollerCommand::CommitState));
}

#[test]
fn user_scroll_key_accepts_space_aliases() {
    assert_eq!(UserScrollKey::from_key_str(" "), Some(UserScrollKey::Space));
    assert_eq!(
        UserScrollKey::from_key_str("Space"),
        Some(UserScrollKey::Space)
    );
    assert_eq!(
        UserScrollKey::from_key_str("Spacebar"),
        Some(UserScrollKey::Space)
    );

    let mut state = MessageScrollerState::new().with_auto_scroll(true);
    assert_eq!(state.mode(), MessageScrollerMode::FollowingBottom);
    assert!(state.handle_key_down("Spacebar"));
    assert_eq!(state.mode(), MessageScrollerMode::FreeScrolling);
}

#[test]
fn attrs_projections_and_spacer_gap_margin_match_contract() {
    let mut state = MessageScrollerState::new();
    let vp = sample_viewport(50.0, 200.0, 600.0);
    let items = sample_items(6, 100.0, 50.0);
    state.commit_scroll_state(&items, &vp, BlockPadding::ZERO);
    state.set_autoscrolling(true);

    let root = state.root_attrs();
    assert_eq!(root.data_scrollable(), Some("start end"));
    assert_eq!(root.data_autoscrolling(), Some(""));
    assert_eq!(root.data_pending_scroll(), Some(""));

    let viewport = state.viewport_attrs();
    assert_eq!(viewport.role(), "region");
    assert_eq!(viewport.aria_label(), "Messages");
    assert_eq!(viewport.tabindex(), 0);
    assert_eq!(viewport.data_scrollable(), Some("start end"));

    let content = state.content_attrs();
    assert_eq!(content.role(), "log");
    assert_eq!(content.aria_relevant(), "additions");

    state.set_spacer_gap(12.0);
    let hidden_spacer = state.spacer_attrs();
    assert_eq!(hidden_spacer.aria_hidden(), "true");
    assert_eq!(hidden_spacer.data_message_scroller_spacer(), "");
    assert!(hidden_spacer.is_hidden());
    assert_eq!(hidden_spacer.margin_top_px(), None);
    assert!(hidden_spacer.inline_style().contains("margin-top: 0px;"));

    let active_spacer = MessageScrollerSpacerAttrs::new(120.0, 12.0);
    assert!(!active_spacer.is_hidden());
    assert_eq!(active_spacer.height_px(), 120.0);
    assert_eq!(active_spacer.margin_top_px(), Some(-12.0));
    assert!(active_spacer.inline_style().contains("height: 120px;"));
    assert!(active_spacer.inline_style().contains("margin-top: -12px;"));

    let item = state.item_attrs(Some(String::from("m1")), true);
    assert_eq!(item.data_message_id(), Some("m1"));
    assert_eq!(item.data_scroll_anchor(), "true");

    let end_btn = state.button_attrs(ButtonDirection::End);
    assert_eq!(end_btn.button_type(), "button");
    assert!(!end_btn.is_inert());
    assert_eq!(end_btn.tabindex(), None);
    assert_eq!(end_btn.data_active(), "true");
    assert_eq!(end_btn.data_direction(), "end");

    let inactive_btn = MessageScrollerButtonAttrs::new(ButtonDirection::Start, false);
    assert!(inactive_btn.is_inert());
    assert_eq!(inactive_btn.tabindex(), Some(-1));
    assert_eq!(inactive_btn.data_active(), "false");
    assert_eq!(inactive_btn.data_direction(), "start");
}

#[test]
fn provider_default_scroll_position_is_inherited_when_root_omits_and_overridden_when_root_sets() {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;

    fn capture_resolved(
        provider_pos: Option<DefaultScrollPosition>,
        root_pos: Option<DefaultScrollPosition>,
    ) -> Option<DefaultScrollPosition> {
        let captured: Rc<RefCell<Option<Option<DefaultScrollPosition>>>> =
            Rc::new(RefCell::new(None));
        let captured_for_app = Rc::clone(&captured);

        #[derive(Props, Clone)]
        struct ProbeProps {
            provider_pos: Option<DefaultScrollPosition>,
            root_pos: Option<DefaultScrollPosition>,
            captured: Rc<RefCell<Option<Option<DefaultScrollPosition>>>>,
        }

        impl PartialEq for ProbeProps {
            fn eq(&self, other: &Self) -> bool {
                self.provider_pos == other.provider_pos
                    && self.root_pos == other.root_pos
                    && Rc::ptr_eq(&self.captured, &other.captured)
            }
        }

        #[component]
        fn Reader(captured: Rc<RefCell<Option<Option<DefaultScrollPosition>>>>) -> Element {
            let ctx = use_message_scroller_context();
            let resolved = ctx.runtime.state.read().default_scroll_position();
            *captured.borrow_mut() = Some(resolved);
            rsx! { div {} }
        }

        #[component]
        fn App(props: ProbeProps) -> Element {
            let inner = if let Some(pos) = props.root_pos {
                rsx! {
                    MessageScrollerRoot {
                        default_scroll_position: Some(pos),
                        Reader { captured: props.captured.clone() }
                    }
                }
            } else {
                // Omit `default_scroll_position` completely so `#[props(default)]` (= None) applies.
                rsx! {
                    MessageScrollerRoot {
                        Reader { captured: props.captured.clone() }
                    }
                }
            };

            rsx! {
                MessageScrollerProvider {
                    default_scroll_position: props.provider_pos,
                    {inner}
                }
            }
        }

        let mut vdom = VirtualDom::new_with_props(
            App,
            ProbeProps {
                provider_pos,
                root_pos,
                captured: captured_for_app,
            },
        );
        vdom.rebuild_in_place();

        captured
            .borrow()
            .expect("Reader component should have captured resolved default_scroll_position")
    }

    // Provider sets Start, Root omits -> inherits Start.
    assert_eq!(
        capture_resolved(Some(DefaultScrollPosition::Start), None),
        Some(DefaultScrollPosition::Start)
    );

    // Provider sets Start, Root explicitly sets End -> Root overrides to End.
    assert_eq!(
        capture_resolved(
            Some(DefaultScrollPosition::Start),
            Some(DefaultScrollPosition::End),
        ),
        Some(DefaultScrollPosition::End)
    );

    // Provider sets Start, Root explicitly sets LastAnchor -> Root overrides to LastAnchor.
    assert_eq!(
        capture_resolved(
            Some(DefaultScrollPosition::Start),
            Some(DefaultScrollPosition::LastAnchor),
        ),
        Some(DefaultScrollPosition::LastAnchor)
    );

    // Neither Provider nor Root sets it -> falls back to End.
    assert_eq!(
        capture_resolved(None, None),
        Some(DefaultScrollPosition::End)
    );
}

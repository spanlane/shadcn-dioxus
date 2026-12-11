#![cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#![allow(non_snake_case)]

use blitz_dom::Document;
use blitz_test_harness::Harness;
use blitz_traits::SmolStr;
use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent, UiEventData};
use dioxus::prelude::keyboard_types::{Code, Key, Location, Modifiers};
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use shadcn_dioxus_primitives::message_scroller::{
    ButtonDirection, DefaultScrollPosition, MessageScrollerButton, MessageScrollerContent,
    MessageScrollerItem, MessageScrollerMode, MessageScrollerProvider, MessageScrollerRoot,
    MessageScrollerViewport, use_message_scroller,
};

fn mount_native(app: fn() -> Element) -> Harness<DioxusDocument> {
    let mut opts = blitz_test_harness::HarnessOptions::default();
    opts.width = 1024;
    opts.height = 768;
    let mut doc = DioxusDocument::new(
        VirtualDom::new(app),
        blitz_dom::DocumentConfig {
            viewport: Some(blitz_traits::shell::Viewport::new(
                opts.width,
                opts.height,
                opts.scale,
                opts.color_scheme,
            )),
            base_url: opts.base_url,
            net_provider: opts.net_provider,
            ..Default::default()
        },
    );
    let native_doc = oxidase::dom::Document::from_base(doc.inner.clone());
    native_doc.attach_engine_bridges();
    oxidase::dom::Document::set_current(Some(native_doc.clone()));
    let doc_for_vdom = native_doc;
    doc.vdom.in_scope(dioxus::core::ScopeId::ROOT, move || {
        provide_context(doc_for_vdom);
    });
    doc.initial_build();
    let mut harness = Harness::wrap(doc);
    drain_polls(&mut harness);
    harness
}

fn drain_polls(harness: &mut Harness<DioxusDocument>) {
    for _ in 0..4 {
        if !harness.doc.poll(None) {
            break;
        }
    }
    let time = harness.time();
    let mut doc = harness.doc.inner_mut();
    let ts = (doc.time_origin() + std::time::Duration::from_secs_f64(time.max(0.0)))
        .max(doc.frame_time());
    doc.resolve_frame(ts);
}

fn advance_frame(harness: &mut Harness<DioxusDocument>, dt_seconds: f64) {
    let native_doc = oxidase::dom::Document::from_base(harness.doc.inner.clone());
    oxidase::dom::Document::set_current(Some(native_doc.clone()));
    let next_time = harness.time() + dt_seconds;
    native_doc.resolve(next_time);
    harness.tick(dt_seconds);
    harness.doc.flush_animation_events();
    oxidase::frame::tick(std::time::Duration::from_secs_f64(dt_seconds));
    harness.pump();
    drain_polls(harness);
}

fn click_selector(harness: &mut Harness<DioxusDocument>, selector: &str) {
    let (cx, cy) = harness.center_of(selector);
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(
        blitz_test_harness::mouse_pointer_event(cx, cy),
    )));
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(
        blitz_test_harness::mouse_pointer_event(cx, cy),
    )));
    drain_polls(harness);
    advance_frame(harness, 0.016);
}

fn pointer_down_selector(harness: &mut Harness<DioxusDocument>, selector: &str) {
    let (cx, cy) = harness.center_of(selector);
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(
        blitz_test_harness::mouse_pointer_event(cx, cy),
    )));
    drain_polls(harness);
    advance_frame(harness, 0.016);
}

fn focus_selector(harness: &mut Harness<DioxusDocument>, selector: &str) {
    let node_id = harness
        .doc
        .inner()
        .query_selector(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("expected node matching `{selector}`"));
    harness.doc.inner_mut().set_focus_to(node_id);
    advance_frame(harness, 0.016);
}

fn send_key_and_pump(harness: &mut Harness<DioxusDocument>, key: Key, code: Code) {
    let text = match &key {
        Key::Character(t) => Some(SmolStr::new(t)),
        _ => None,
    };
    let down_event = BlitzKeyEvent {
        key: key.clone(),
        code,
        modifiers: Modifiers::default(),
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: false,
        state: KeyState::Pressed,
        text,
    };
    let up_event = BlitzKeyEvent {
        key,
        code,
        modifiers: Modifiers::default(),
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: false,
        state: KeyState::Released,
        text: None,
    };
    harness.dispatch(UiEvent::untimed(UiEventData::KeyDown(down_event)));
    harness.dispatch(UiEvent::untimed(UiEventData::KeyUp(up_event)));
    drain_polls(harness);
    advance_frame(harness, 0.016);
}

// ---------------------------------------------------------------------------
// 1. DefaultScrollPosition::Start never emits data-pending-scroll
// ---------------------------------------------------------------------------

#[component]
fn StartPositionApp() -> Element {
    rsx! {
        div {
            style: "width: 400px; height: 200px;",
            MessageScrollerProvider {
                default_scroll_position: Some(DefaultScrollPosition::Start),
                MessageScrollerRoot {
                    id: "ms-start-root",
                    MessageScrollerViewport {
                        id: "ms-start-viewport",
                        style: "height: 200px; overflow-y: auto;",
                        MessageScrollerContent {
                            id: "ms-start-content",
                            MessageScrollerItem {
                                message_id: "m1",
                                div { style: "height: 80px;", "Row 1" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn native_default_scroll_position_start_emits_no_pending_scroll_attr() {
    let harness = mount_native(StartPositionApp);

    for selector in ["#ms-start-root", "#ms-start-viewport"] {
        let id = harness
            .doc
            .inner()
            .query_selector(selector)
            .expect("valid selector")
            .unwrap_or_else(|| panic!("expected `{selector}`"));
        let doc = harness.doc.inner();
        let elem = doc
            .get_node(id)
            .expect("node exists")
            .element_data()
            .expect("element data");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-pending-scroll")),
            None,
            "{selector} must not emit data-pending-scroll for DefaultScrollPosition::Start"
        );
    }
}

// ---------------------------------------------------------------------------
// 2. PointerDown does NOT release FollowingBottom; Spacebar DOES; dynamic append/prepend & spacer
// ---------------------------------------------------------------------------

#[component]
fn ModeReadout() -> Element {
    let scroller = use_message_scroller();
    let mode = scroller.mode().as_str();
    let spacer = scroller.spacer_height();
    rsx! {
        div {
            id: "ms-mode-readout",
            "data-mode": "{mode}",
            "data-spacer": "{spacer}",
        }
    }
}

#[component]
fn InteractiveScrollerApp() -> Element {
    let mut items = use_signal(|| {
        vec![
            ("m1".to_string(), false, "Message 1".to_string()),
            ("m2".to_string(), false, "Message 2".to_string()),
            ("m3".to_string(), false, "Message 3".to_string()),
            ("m4".to_string(), false, "Message 4".to_string()),
        ]
    });
    let mut pointer_down_count = use_signal(|| 0_u32);

    rsx! {
        div {
            style: "width: 420px; display: flex; flex-direction: column; gap: 8px;",
            MessageScrollerProvider {
                auto_scroll: true,
                div {
                    style: "display: flex; gap: 8px;",
                    button {
                        id: "ms-btn-append",
                        onclick: move |_| {
                            let n = items.read().len() + 1;
                            items.write().push((format!("m{n}"), false, format!("Message {n}")));
                        },
                        "Append"
                    }
                    button {
                        id: "ms-btn-prepend",
                        onclick: move |_| {
                            items.write().insert(0, ("m0".to_string(), false, "Older 0".to_string()));
                        },
                        "Prepend"
                    }
                }
                ModeReadout {}
                div {
                    id: "ms-pointer-count",
                    "data-count": "{pointer_down_count}",
                }
                MessageScrollerRoot {
                    id: "ms-root",
                    style: "position: relative; height: 180px;",
                    MessageScrollerViewport {
                        id: "ms-viewport",
                        style: "height: 180px; overflow-y: auto;",
                        on_pointer_down: move |_| {
                            pointer_down_count += 1;
                        },
                        MessageScrollerContent {
                            id: "ms-content",
                            spacer_class_name: "custom-spacer",
                            style: "display: flex; flex-direction: column;",
                            for (mid, anchor, label) in items.read().iter().cloned() {
                                MessageScrollerItem {
                                    key: "{mid}",
                                    message_id: mid,
                                    scroll_anchor: anchor,
                                    div {
                                        style: "height: 80px; flex-shrink: 0;",
                                        "{label}"
                                    }
                                }
                            }
                        }
                    }
                    MessageScrollerButton {
                        id: "ms-jump-end",
                        direction: ButtonDirection::End,
                        "Jump End"
                    }
                }
            }
        }
    }
}

#[test]
fn native_pointer_down_keeps_following_bottom_and_spacebar_releases_and_append_prepend_work() {
    let mut harness = mount_native(InteractiveScrollerApp);
    advance_frame(&mut harness, 0.016);
    advance_frame(&mut harness, 0.016);

    let read_mode = |h: &Harness<DioxusDocument>| -> String {
        let id = h
            .doc
            .inner()
            .query_selector("#ms-mode-readout")
            .expect("valid selector")
            .expect("#ms-mode-readout exists");
        h.doc
            .inner()
            .get_node(id)
            .expect("node")
            .element_data()
            .expect("elem")
            .attr(blitz_dom::LocalName::from("data-mode"))
            .unwrap_or_default()
            .to_string()
    };

    assert_eq!(
        read_mode(&harness),
        MessageScrollerMode::FollowingBottom.as_str(),
        "auto_scroll=true scroller should start in following-bottom"
    );

    // Verify spacer element is rendered with custom class and data-message-scroller-spacer="".
    {
        let spacer_id = harness
            .doc
            .inner()
            .query_selector("[data-message-scroller-spacer]")
            .expect("valid selector")
            .expect("spacer element must be rendered inside MessageScrollerContent");
        let doc = harness.doc.inner();
        let elem = doc
            .get_node(spacer_id)
            .expect("spacer node")
            .element_data()
            .expect("spacer elem");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("aria-hidden")),
            Some("true")
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("class")),
            Some("custom-spacer")
        );
    }

    // Clicking inactive end button while FollowingBottom (data-active="false") must be a no-op.
    {
        let btn_id = harness
            .doc
            .inner()
            .query_selector("#ms-jump-end")
            .expect("valid selector")
            .expect("#ms-jump-end exists");
        let doc = harness.doc.inner();
        let elem = doc
            .get_node(btn_id)
            .expect("btn node")
            .element_data()
            .expect("btn elem");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-active")),
            Some("false"),
            "end jump button should be inactive while following bottom"
        );
    }
    click_selector(&mut harness, "#ms-jump-end");
    assert_eq!(
        read_mode(&harness),
        MessageScrollerMode::FollowingBottom.as_str(),
        "clicking inactive button must not alter mode"
    );

    // PointerDown on viewport fires user on_pointer_down passthrough WITHOUT releasing FollowingBottom.
    pointer_down_selector(&mut harness, "#ms-viewport");
    {
        let count_id = harness
            .doc
            .inner()
            .query_selector("#ms-pointer-count")
            .expect("valid selector")
            .expect("#ms-pointer-count exists");
        let doc = harness.doc.inner();
        let count_val = doc
            .get_node(count_id)
            .expect("node")
            .element_data()
            .expect("elem")
            .attr(blitz_dom::LocalName::from("data-count"));
        assert_eq!(
            count_val,
            Some("1"),
            "user on_pointer_down passthrough must fire"
        );
    }
    assert_eq!(
        read_mode(&harness),
        MessageScrollerMode::FollowingBottom.as_str(),
        "onpointerdown must NOT release FollowingBottom"
    );

    // Spacebar keydown on viewport releases FollowingBottom -> FreeScrolling.
    focus_selector(&mut harness, "#ms-viewport");
    send_key_and_pump(
        &mut harness,
        Key::Character("Spacebar".to_string()),
        Code::Space,
    );
    assert_eq!(
        read_mode(&harness),
        MessageScrollerMode::FreeScrolling.as_str(),
        "Spacebar keydown must release FollowingBottom to FreeScrolling"
    );

    // Dynamic append and prepend mount items in DOM.
    click_selector(&mut harness, "#ms-btn-append");
    advance_frame(&mut harness, 0.016);
    assert!(
        harness
            .doc
            .inner()
            .query_selector("[data-message-id=\"m5\"]")
            .expect("valid selector")
            .is_some(),
        "appended m5 item must mount"
    );

    click_selector(&mut harness, "#ms-btn-prepend");
    advance_frame(&mut harness, 0.016);
    assert!(
        harness
            .doc
            .inner()
            .query_selector("[data-message-id=\"m0\"]")
            .expect("valid selector")
            .is_some(),
        "prepended m0 item must mount"
    );
}

#![cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#![allow(non_snake_case)]

use blitz_dom::Document;
use blitz_test_harness::Harness;
use blitz_traits::SmolStr;
use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent, UiEventData};
use dioxus::prelude::keyboard_types::{Code, Key, Location, Modifiers, NamedKey};
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use shadcn_dioxus::{
    Button, ButtonDirection, ButtonVariant, Carousel, CarouselContent, CarouselItem, CarouselNext,
    CarouselPrevious, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerDirection,
    DrawerFooter, DrawerHeader, DrawerSnapPoint, DrawerTitle, DrawerTrigger, MessageScroller,
    MessageScrollerButton, MessageScrollerContent, MessageScrollerItem, MessageScrollerProvider,
    MessageScrollerViewport, Questionnaire, QuestionnaireActions, QuestionnaireChoice,
    QuestionnaireChoiceDefinition, QuestionnaireChoices, QuestionnaireDescription,
    QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireNext, QuestionnairePrevious,
    QuestionnaireProgress, QuestionnaireShortcutMode, QuestionnaireSubmit, QuestionnaireSubmitData,
    QuestionnaireTitle, ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup,
    SHADCN_BASE_CSS,
};

const B5_TEST_UTILITY_CSS: &str = r#"
button { min-width: 36px; min-height: 32px; padding: 4px 12px; }
.flex { display: flex; }
.flex-col { flex-direction: column; }
.inline-flex { display: inline-flex; }
.relative { position: relative; }
.overflow-hidden { overflow: hidden; }
.overflow-y-auto { overflow-y: auto; }
.w-full { width: 100%; }
.h-full { height: 100%; }
.min-w-0 { min-width: 0; }
.shrink-0 { flex-shrink: 0; }
.grow-0 { flex-grow: 0; }
.basis-full { flex-basis: 100%; }
.w-px { width: 8px; }
.cn-drawer-popup { width: 100%; min-height: 200px; padding: 16px; background: #ffffff; }
.cn-drawer-content-base { width: 100%; min-height: 160px; }
.cn-resizable-handle { width: 8px; height: 100%; flex-shrink: 0; }
.cn-questionnaire-choice { position: relative; display: flex; min-height: 44px; padding: 8px 12px; }
.cn-questionnaire-choice-input { position: absolute; inset: 0; width: 100%; height: 100%; }
"#;

fn mount_native(app: fn() -> Element) -> Harness<DioxusDocument> {
    let opts = blitz_test_harness::HarnessOptions {
        width: 1280,
        height: 900,
        ..Default::default()
    };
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
    oxidase::frame::tick(std::time::Duration::from_secs_f64(dt_seconds));
    harness.pump();
    drain_polls(harness);
}

fn click_selector(harness: &mut Harness<DioxusDocument>, selector: &str) {
    let node_id = harness
        .doc
        .inner()
        .query_selector(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("expected node matching `{selector}`"));
    let (cx, cy) = {
        let doc = harness.doc.inner();
        let node = doc.get_node(node_id).expect("node exists");
        let rect = node.final_layout();
        let abs = node.absolute_position(0.0, 0.0);
        (abs.x + rect.size.width * 0.5, abs.y + rect.size.height * 0.5)
    };
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(
        blitz_test_harness::mouse_pointer_event(cx, cy),
    )));
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(
        blitz_test_harness::mouse_pointer_event(cx, cy),
    )));
    drain_polls(harness);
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

// ---------------------------------------------------------------------------
// 1. Drawer
// ---------------------------------------------------------------------------

#[component]
fn B5DrawerApp() -> Element {
    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B5_TEST_UTILITY_CSS} }
        div {
            style: "padding: 24px;",
            Drawer {
                id: "b5-drawer",
                direction: DrawerDirection::Bottom,
                snap_points: vec![
                    DrawerSnapPoint::Fraction(0.4),
                    DrawerSnapPoint::Fraction(0.85),
                ],
                default_snap_point: Some(DrawerSnapPoint::Fraction(0.4)),
                DrawerTrigger {
                    id: "b5-drawer-trigger",
                    "Open Drawer"
                }
                DrawerContent {
                    id: "b5-drawer-content",
                    portal_disabled: true,
                    DrawerHeader {
                        DrawerTitle { "Move Goal" }
                        DrawerDescription { "Adjust your daily activity target." }
                    }
                    DrawerFooter {
                        DrawerClose {
                            id: "b5-drawer-close",
                            "Close Drawer"
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn blitz_native_b5_drawer_open_snap_points_and_close() {
    let mut harness = mount_native(B5DrawerApp);
    advance_frame(&mut harness, 0.016);

    assert!(
        harness
            .doc
            .inner()
            .query_selector("#b5-drawer-content")
            .expect("valid selector")
            .is_none(),
        "expected #b5-drawer-content to be closed initially"
    );

    click_selector(&mut harness, "#b5-drawer-trigger");
    advance_frame(&mut harness, 0.05);

    let content_id = harness
        .doc
        .inner()
        .query_selector("#b5-drawer-content")
        .expect("valid selector")
        .expect("#b5-drawer-content (DrawerPopup) must mount after clicking #b5-drawer-trigger");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(content_id).expect("drawer popup node");
        let elem = node.element_data().expect("drawer popup element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-slot")),
            Some("drawer-popup"),
            "expected #b5-drawer-content to render as Base UI DrawerPopup (GAP-09)"
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("role")),
            Some("dialog"),
            "expected #b5-drawer-content role=\"dialog\""
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-open")),
            Some(""),
            "expected #b5-drawer-content data-open=\"\""
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-swipe-direction")),
            Some("down"),
            "expected #b5-drawer-content data-swipe-direction=\"down\""
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-swipe-axis")),
            Some("y"),
            "expected #b5-drawer-content data-swipe-axis=\"y\""
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-snap-points")),
            Some(""),
            "expected #b5-drawer-content data-snap-points=\"\""
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-snap-point")),
            Some("0.4"),
            "expected #b5-drawer-content active snap point 0.4"
        );
        let style_attr = elem
            .attr(blitz_dom::LocalName::from("style"))
            .unwrap_or_default();
        assert!(
            style_attr.contains("--drawer-swipe-movement-x:")
                && style_attr.contains("--drawer-swipe-movement-y:"),
            "expected Base UI swipe movement CSS variables on #b5-drawer-content, got `{style_attr}`"
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on #b5-drawer-content, got {:?}",
            layout.size
        );
        assert!(
            doc.query_selector("[data-slot=\"drawer-overlay\"]")
                .expect("valid overlay selector")
                .is_some(),
            "expected modal drawer to mount [data-slot=\"drawer-overlay\"]"
        );
        assert!(
            doc.query_selector("[data-slot=\"drawer-viewport\"]")
                .expect("valid viewport selector")
                .is_some(),
            "expected drawer to mount [data-slot=\"drawer-viewport\"]"
        );
        assert!(
            doc.query_selector("[data-slot=\"drawer-content\"]")
                .expect("valid inner content selector")
                .is_some(),
            "expected drawer to mount inner [data-slot=\"drawer-content\"]"
        );
    }

    // Click #b5-drawer-close using its post-transform visual rect (accounting for
    // snap-point CSS transform translate3d) so hit-testing lands directly on the button.
    let (close_cx, close_cy) = {
        let doc = harness.doc.inner();
        let nid = doc
            .query_selector("#b5-drawer-close")
            .expect("valid selector")
            .expect("#b5-drawer-close must exist");
        if let Some(rect) = doc.bounding_client_rect(nid)
            && rect.width > 0.0
            && rect.height > 0.0
        {
            (
                (rect.x + rect.width * 0.5) as f32,
                (rect.y + rect.height * 0.5) as f32,
            )
        } else {
            let node = doc.get_node(nid).expect("close node");
            let rect = node.final_layout();
            let abs = node.absolute_position(0.0, 0.0);
            (abs.x + rect.size.width * 0.5, abs.y + rect.size.height * 0.5)
        }
    };
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(
        blitz_test_harness::mouse_pointer_event(close_cx, close_cy),
    )));
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(
        blitz_test_harness::mouse_pointer_event(close_cx, close_cy),
    )));
    drain_polls(&mut harness);
    for _ in 0..8 {
        advance_frame(&mut harness, 0.08);
    }

    let closed_cleanly = match harness
        .doc
        .inner()
        .query_selector("#b5-drawer-content")
        .expect("valid selector")
    {
        None => true,
        Some(node_id) => {
            let doc = harness.doc.inner();
            let node = doc.get_node(node_id).expect("drawer popup node");
            let elem = node.element_data().expect("drawer popup element");
            elem.attr(blitz_dom::LocalName::from("data-open")).is_none()
        }
    };
    assert!(
        closed_cleanly,
        "expected #b5-drawer-close to close or unmount #b5-drawer-content"
    );

    let trigger_id = harness
        .doc
        .inner()
        .query_selector("#b5-drawer-trigger")
        .expect("valid selector")
        .expect("#b5-drawer-trigger must exist");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(trigger_id).expect("drawer trigger node");
        let elem = node.element_data().expect("drawer trigger element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("aria-expanded")),
            Some("false"),
            "expected #b5-drawer-trigger aria-expanded=\"false\" after close"
        );
    }
}

#[component]
fn B5DrawerStyloCalcGateApp() -> Element {
    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B5_TEST_UTILITY_CSS} }
        div {
            style: "position: relative; width: 640px; height: 600px;",
            // Ending-style overlay probe matching SHADCN_BASE_CSS:
            // `[data-slot="drawer-overlay"][data-ending-style]:not([data-ending-style="false"])`
            // `transition-duration: calc(var(--drawer-swipe-strength, 1) * 400ms);`
            div {
                id: "stylo-gate-overlay-ending",
                "data-slot": "drawer-overlay",
                "data-ending-style": "",
                style: "--drawer-swipe-strength: 0.5;",
            }
            // Ending-style popup probe matching SHADCN_BASE_CSS:
            // `[data-slot="drawer-popup"][data-ending-style]:not([data-ending-style="false"])`
            // `transition-duration: calc(var(--drawer-swipe-strength, 1) * 400ms);`
            div {
                id: "stylo-gate-popup-ending",
                "data-slot": "drawer-popup",
                "data-swipe-direction": "down",
                "data-swipe-axis": "y",
                "data-ending-style": "",
                style: "--drawer-swipe-strength: 0.5; --drawer-height: 300px; --drawer-frontmost-height: 300px; width: 400px; height: 300px;",
            }
            // Nested stack transform probe (down):
            // Expected: --stack-scale=0.95, --stack-peek-offset=16px, --translate-y=-31px
            div {
                id: "stylo-gate-popup-nested-down",
                "data-slot": "drawer-popup",
                "data-swipe-direction": "down",
                "data-swipe-axis": "y",
                "data-open": "",
                "data-nested-drawer-open": "",
                style: "--nested-drawers: 1; --drawer-swipe-progress: 0; --drawer-height: 300px; --drawer-frontmost-height: 300px; --drawer-snap-point-offset: 0px; --drawer-swipe-movement-y: 0px; width: 400px;",
            }
            // Nested stack transform probe (right):
            // Expected: --stack-scale=0.95, --stack-peek-offset=16px, --translate-x=calc(-16px - 5%)
            div {
                id: "stylo-gate-popup-nested-right",
                "data-slot": "drawer-popup",
                "data-swipe-direction": "right",
                "data-swipe-axis": "x",
                "data-open": "",
                "data-nested-drawer-open": "",
                style: "--nested-drawers: 1; --drawer-swipe-progress: 0; --drawer-height: 300px; --drawer-frontmost-height: 300px; --drawer-swipe-movement-x: 0px; width: 400px; height: 300px;",
            }
        }
    }
}

#[test]
fn blitz_native_b5_drawer_stylo_calc_transition_duration_and_nested_stack_transforms() {
    let mut harness = mount_native(B5DrawerStyloCalcGateApp);
    advance_frame(&mut harness, 0.016);

    let doc = harness.doc.inner();

    // 1. Inspect Stylo resolved transition-duration on DrawerOverlay and DrawerPopup
    //    under `calc(var(--drawer-swipe-strength, 1) * 400ms)` with `--drawer-swipe-strength: 0.5`.
    for (label, sel) in [
        ("drawer-overlay[data-ending-style]", "#stylo-gate-overlay-ending"),
        ("drawer-popup[data-ending-style]", "#stylo-gate-popup-ending"),
    ] {
        let node_id = doc
            .query_selector(sel)
            .expect("valid selector")
            .unwrap_or_else(|| panic!("expected `{sel}`"));
        let node = doc.get_node(node_id).expect("node");
        let style = node.primary_styles().expect("Stylo primary_styles");
        let durations = &style.get_ui().transition_duration;
        let first_secs = if style.get_ui().transition_duration_count() > 0 {
            style.get_ui().transition_duration_at(0).seconds()
        } else {
            0.0
        };
        eprintln!(
            "[STYLO_CALC_GATE] {label} transition_duration={durations:?} first_secs={first_secs}"
        );
        assert!(
            (first_secs - 0.2).abs() < 0.01,
            "[STYLO_CALC_GATE BLOCKER] {label}: expected transition-duration ~0.2s from calc(0.5 * 400ms), got {first_secs}s (raw={durations:?})"
        );
    }

    // 2. Inspect Stylo resolved nested clamp()/max()/calc() transform chain on DrawerPopup (down & right).
    for (label, sel) in [
        ("drawer-popup[down][nested=1]", "#stylo-gate-popup-nested-down"),
        ("drawer-popup[right][nested=1]", "#stylo-gate-popup-nested-right"),
    ] {
        let node_id = doc
            .query_selector(sel)
            .expect("valid selector")
            .unwrap_or_else(|| panic!("expected `{sel}`"));
        let node = doc.get_node(node_id).expect("node");
        let style = node.primary_styles().expect("Stylo primary_styles");
        let transform = &style.get_box().transform;
        let transform_dbg = format!("{transform:?}");
        let layout = node.final_layout();
        eprintln!(
            "[STYLO_CALC_GATE] {label} transform={transform_dbg} layout={:?}",
            layout.size
        );
        assert!(
            transform_dbg.contains("Translate3D") && transform_dbg.contains("Scale("),
            "[STYLO_CALC_GATE BLOCKER] {label}: expected Translate3D + Scale from nested clamp()/max()/calc(), got {transform_dbg}"
        );
        assert!(
            transform_dbg.contains("0.95"),
            "[STYLO_CALC_GATE BLOCKER] {label}: expected --stack-scale=0.95 in transform, got {transform_dbg}"
        );
    }

    // Verify exact -31px on down nested transform (-16px peek - 0.05 * 300px shrink = -31px).
    {
        let node_id = doc
            .query_selector("#stylo-gate-popup-nested-down")
            .unwrap()
            .unwrap();
        let style = doc.get_node(node_id).unwrap().primary_styles().unwrap();
        let transform_dbg = format!("{:?}", style.get_box().transform);
        assert!(
            transform_dbg.contains("-31."),
            "[STYLO_CALC_GATE BLOCKER] down nested --translate-y expected -31px, got {transform_dbg}"
        );
    }
}

// ---------------------------------------------------------------------------
// 2. Resizable
// ---------------------------------------------------------------------------

#[component]
fn B5ResizableApp() -> Element {
    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B5_TEST_UTILITY_CSS} }
        div {
            style: "padding: 24px; width: 640px; height: 240px;",
            ResizablePanelGroup {
                id: "b5-resizable-group",
                orientation: ResizableOrientation::Horizontal,
                default_layout: Some(vec![40.0, 60.0]),
                ResizablePanel {
                    id: "b5-resizable-panel-1",
                    default_size: Some(40.0),
                    min_size: 20.0,
                    div { style: "padding: 12px;", "Panel One" }
                }
                ResizableHandle {
                    id: "b5-resizable-handle",
                    with_handle: true,
                }
                ResizablePanel {
                    id: "b5-resizable-panel-2",
                    default_size: Some(60.0),
                    min_size: 20.0,
                    div { style: "padding: 12px;", "Panel Two" }
                }
            }
        }
    }
}

#[test]
fn blitz_native_b5_resizable_keyboard_arrow_right_updates_aria_and_flex_basis() {
    let mut harness = mount_native(B5ResizableApp);
    advance_frame(&mut harness, 0.016);

    let group_id = harness
        .doc
        .inner()
        .query_selector("#b5-resizable-group")
        .expect("valid selector")
        .expect("#b5-resizable-group must exist");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(group_id).expect("group node");
        let elem = node.element_data().expect("group element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("aria-orientation")),
            Some("horizontal"),
            "expected #b5-resizable-group aria-orientation=\"horizontal\""
        );
    }

    let initial_value: f64 = {
        let handle_id = harness
            .doc
            .inner()
            .query_selector("#b5-resizable-handle")
            .expect("valid selector")
            .expect("#b5-resizable-handle must exist");
        let doc = harness.doc.inner();
        let node = doc.get_node(handle_id).expect("handle node");
        let elem = node.element_data().expect("handle element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("role")),
            Some("separator"),
            "expected #b5-resizable-handle role=\"separator\""
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("aria-orientation")),
            Some("vertical"),
            "expected #b5-resizable-handle aria-orientation=\"vertical\""
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("tabindex")),
            Some("0"),
            "expected #b5-resizable-handle tabindex=\"0\""
        );
        elem.attr(blitz_dom::LocalName::from("aria-valuenow"))
            .expect("initial aria-valuenow")
            .parse::<f64>()
            .expect("numeric aria-valuenow")
    };
    assert_eq!(initial_value, 40.0, "expected initial aria-valuenow to be 40");

    let initial_panel1_style = {
        let panel1_id = harness
            .doc
            .inner()
            .query_selector("#b5-resizable-panel-1")
            .expect("valid selector")
            .expect("#b5-resizable-panel-1 must exist");
        let doc = harness.doc.inner();
        let node = doc.get_node(panel1_id).expect("panel 1 node");
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on #b5-resizable-panel-1, got {:?}",
            layout.size
        );
        node.element_data()
            .expect("panel 1 element")
            .attr(blitz_dom::LocalName::from("style"))
            .unwrap_or_default()
            .to_string()
    };
    assert!(
        initial_panel1_style.contains("flex: 0 1 40%"),
        "expected initial panel 1 flex-basis 40%, got `{initial_panel1_style}`"
    );

    focus_selector(&mut harness, "#b5-resizable-handle");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );

    let next_value: f64 = {
        let handle_id = harness
            .doc
            .inner()
            .query_selector("#b5-resizable-handle")
            .expect("valid selector")
            .expect("#b5-resizable-handle must exist after ArrowRight");
        let doc = harness.doc.inner();
        let node = doc.get_node(handle_id).expect("handle node");
        let elem = node.element_data().expect("handle element");
        elem.attr(blitz_dom::LocalName::from("aria-valuenow"))
            .expect("updated aria-valuenow")
            .parse::<f64>()
            .expect("numeric aria-valuenow")
    };
    assert!(
        next_value > initial_value,
        "expected ArrowRight to increment aria-valuenow from {initial_value}, got {next_value}"
    );

    let next_panel1_style = {
        let panel1_id = harness
            .doc
            .inner()
            .query_selector("#b5-resizable-panel-1")
            .expect("valid selector")
            .expect("#b5-resizable-panel-1 must exist after ArrowRight");
        let doc = harness.doc.inner();
        let node = doc.get_node(panel1_id).expect("panel 1 node");
        node.element_data()
            .expect("panel 1 element")
            .attr(blitz_dom::LocalName::from("style"))
            .unwrap_or_default()
            .to_string()
    };
    assert!(
        next_panel1_style != initial_panel1_style && next_panel1_style.contains("flex: 0 1 41%"),
        "expected ArrowRight to update panel 1 flex-basis to 41%, got `{next_panel1_style}`"
    );
}

// ---------------------------------------------------------------------------
// 3. Carousel
// ---------------------------------------------------------------------------

#[component]
fn B5CarouselApp() -> Element {
    let mut active_index = use_signal(|| 0usize);

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B5_TEST_UTILITY_CSS} }
        div {
            style: "padding: 24px 72px; width: 480px;",
            div {
                id: "b5-carousel-status",
                "data-index": "{active_index}",
                "Slide {active_index() + 1} of 3"
            }
            Carousel {
                id: "b5-carousel",
                on_select: move |idx| active_index.set(idx),
                CarouselContent {
                    id: "b5-carousel-content",
                    CarouselItem {
                        index: Some(0),
                        div { style: "padding: 24px;", "Slide 1" }
                    }
                    CarouselItem {
                        index: Some(1),
                        div { style: "padding: 24px;", "Slide 2" }
                    }
                    CarouselItem {
                        index: Some(2),
                        div { style: "padding: 24px;", "Slide 3" }
                    }
                }
                CarouselPrevious { id: "b5-carousel-prev" }
                CarouselNext { id: "b5-carousel-next" }
            }
        }
    }
}

#[test]
fn blitz_native_b5_carousel_next_advances_index_and_translate3d() {
    let mut harness = mount_native(B5CarouselApp);
    advance_frame(&mut harness, 0.016);

    {
        let status_id = harness
            .doc
            .inner()
            .query_selector("#b5-carousel-status")
            .expect("valid selector")
            .expect("#b5-carousel-status must exist");
        let doc = harness.doc.inner();
        let elem = doc
            .get_node(status_id)
            .expect("status node")
            .element_data()
            .expect("status element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-index")),
            Some("0"),
            "expected initial #b5-carousel-status data-index=\"0\""
        );
    }

    click_selector(&mut harness, "#b5-carousel-next");
    advance_frame(&mut harness, 0.05);

    {
        let status_id = harness
            .doc
            .inner()
            .query_selector("#b5-carousel-status")
            .expect("valid selector")
            .expect("#b5-carousel-status must exist after Next click");
        let doc = harness.doc.inner();
        let elem = doc
            .get_node(status_id)
            .expect("status node")
            .element_data()
            .expect("status element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-index")),
            Some("1"),
            "expected #b5-carousel-status data-index=\"1\" after clicking #b5-carousel-next"
        );
    }

    {
        let content_id = harness
            .doc
            .inner()
            .query_selector("#b5-carousel-content")
            .expect("valid selector")
            .expect("#b5-carousel-content must exist");
        let doc = harness.doc.inner();
        let node = doc.get_node(content_id).expect("carousel content node");
        let style_attr = node
            .element_data()
            .expect("carousel content element")
            .attr(blitz_dom::LocalName::from("style"))
            .unwrap_or_default();
        assert!(
            style_attr.contains("translate3d(-480px, 0px, 0)"),
            "expected #b5-carousel-content style to contain measured pixel snap translate3d(-480px, 0px, 0), got `{style_attr}`"
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on #b5-carousel-content, got {:?}",
            layout.size
        );
    }
}

// ---------------------------------------------------------------------------
// 4. MessageScroller
// ---------------------------------------------------------------------------

#[component]
fn B5MessageScrollerApp() -> Element {
    let mut messages = use_signal(|| {
        vec![
            "Message 1: Initialized session.".to_string(),
            "Message 2: Connected to runtime.".to_string(),
            "Message 3: Ready for streaming.".to_string(),
        ]
    });

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B5_TEST_UTILITY_CSS} }
        div {
            style: "padding: 24px; width: 420px; display: flex; flex-direction: column; gap: 12px;",
            MessageScrollerProvider {
                Button {
                    id: "b5-scroller-append",
                    variant: ButtonVariant::Outline,
                    on_press: move |_| {
                        let next_num = messages.read().len() + 1;
                        messages.write().push(format!("Message {next_num}: Appended entry."));
                    },
                    "Append Message"
                }
                div {
                    style: "height: 220px; position: relative;",
                    MessageScroller {
                        id: "b5-scroller",
                        auto_scroll: true,
                        MessageScrollerViewport {
                            id: "b5-scroller-viewport",
                            MessageScrollerContent {
                                id: "b5-scroller-content",
                                for (idx, text) in messages.read().iter().enumerate() {
                                    MessageScrollerItem {
                                        key: "b5-msg-{idx}",
                                        message_id: "msg-{idx}",
                                        div {
                                            style: "padding: 8px 12px;",
                                            "{text}"
                                        }
                                    }
                                }
                            }
                        }
                        MessageScrollerButton {
                            id: "b5-scroller-jump",
                            direction: ButtonDirection::End,
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn blitz_native_b5_message_scroller_log_append_and_jump_button() {
    let mut harness = mount_native(B5MessageScrollerApp);
    advance_frame(&mut harness, 0.016);

    {
        let content_id = harness
            .doc
            .inner()
            .query_selector("#b5-scroller-content")
            .expect("valid selector")
            .expect("#b5-scroller-content must exist");
        let doc = harness.doc.inner();
        let node = doc.get_node(content_id).expect("scroller content node");
        let elem = node.element_data().expect("scroller content element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("role")),
            Some("log"),
            "expected #b5-scroller-content role=\"log\""
        );
    }

    {
        let jump_id = harness
            .doc
            .inner()
            .query_selector("#b5-scroller-jump")
            .expect("valid selector")
            .expect("#b5-scroller-jump must exist");
        let doc = harness.doc.inner();
        let node = doc.get_node(jump_id).expect("jump button node");
        let elem = node.element_data().expect("jump button element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-slot")),
            Some("message-scroller-button"),
            "expected #b5-scroller-jump data-slot=\"message-scroller-button\""
        );
    }

    assert!(
        harness
            .doc
            .inner()
            .query_selector("[data-slot=\"message-scroller-item\"][data-message-id=\"msg-3\"]")
            .expect("valid selector")
            .is_none(),
        "expected msg-3 to not exist before clicking #b5-scroller-append"
    );

    click_selector(&mut harness, "#b5-scroller-append");
    advance_frame(&mut harness, 0.05);

    let appended_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"message-scroller-item\"][data-message-id=\"msg-3\"]")
        .expect("valid selector")
        .expect("msg-3 item must mount after clicking #b5-scroller-append");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(appended_id).expect("appended item node");
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on appended message item, got {:?}",
            layout.size
        );
    }
}

// ---------------------------------------------------------------------------
// 5. Questionnaire
// ---------------------------------------------------------------------------

#[component]
fn B5QuestionnaireApp() -> Element {
    let mut submitted_answer = use_signal(|| Option::<String>::None);

    let items = vec![
        QuestionnaireItemDefinition::new("framework")
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("dioxus"),
                QuestionnaireChoiceDefinition::new("leptos"),
            ]),
        QuestionnaireItemDefinition::new("target")
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("native"),
                QuestionnaireChoiceDefinition::new("web"),
            ]),
    ];

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B5_TEST_UTILITY_CSS} }
        div {
            style: "padding: 24px; width: 480px; display: flex; flex-direction: column; gap: 12px;",
            Questionnaire {
                id: "b5-questionnaire",
                items: Some(items),
                shortcuts: Some(QuestionnaireShortcutMode::Letters),
                on_submit: move |data: QuestionnaireSubmitData| {
                    let framework = data
                        .values
                        .get("framework")
                        .and_then(|v| v.choices.first().cloned())
                        .unwrap_or_default();
                    let target = data
                        .values
                        .get("target")
                        .and_then(|v| v.choices.first().cloned())
                        .unwrap_or_default();
                    submitted_answer.set(Some(format!("framework={framework}, target={target}")));
                },
                QuestionnaireProgress { id: "b5-q-progress" }
                QuestionnaireItem {
                    id: "b5-q-step-1",
                    name: "framework",
                    required: true,
                    QuestionnaireTitle { "Step 1: Choose UI framework" }
                    QuestionnaireDescription { "Select one option (A or B)." }
                    QuestionnaireChoices {
                        QuestionnaireChoice {
                            id: "b5-q-step1-a",
                            value: "dioxus",
                            "Dioxus"
                        }
                        QuestionnaireChoice {
                            id: "b5-q-step1-b",
                            value: "leptos",
                            "Leptos"
                        }
                    }
                }
                QuestionnaireItem {
                    id: "b5-q-step-2",
                    name: "target",
                    required: true,
                    QuestionnaireTitle { "Step 2: Choose render target" }
                    QuestionnaireDescription { "Select your primary host." }
                    QuestionnaireChoices {
                        QuestionnaireChoice {
                            id: "b5-q-step2-a",
                            value: "native",
                            "Blitz Native"
                        }
                        QuestionnaireChoice {
                            id: "b5-q-step2-b",
                            value: "web",
                            "WASM Web"
                        }
                    }
                }
                QuestionnaireActions {
                    QuestionnairePrevious { id: "b5-q-prev" }
                    QuestionnaireNext { id: "b5-q-next" }
                    QuestionnaireSubmit { id: "b5-q-submit" }
                }
            }
            div {
                id: "b5-q-result",
                "data-submitted": if submitted_answer.read().is_some() { "true" } else { "false" },
                "data-answer": submitted_answer.read().clone().unwrap_or_default(),
                if let Some(answer) = submitted_answer.read().as_ref() {
                    "Submitted: {answer}"
                } else {
                    "Pending submission"
                }
            }
        }
    }
}

#[test]
fn blitz_native_b5_questionnaire_two_step_letter_shortcuts_and_submit() {
    let mut harness = mount_native(B5QuestionnaireApp);
    advance_frame(&mut harness, 0.016);

    // 1. Verify letter shortcuts A/B are projected on Step 1 choices.
    {
        let choice_a_id = harness
            .doc
            .inner()
            .query_selector("#b5-q-step1-a")
            .expect("valid selector")
            .expect("#b5-q-step1-a must exist");
        let choice_b_id = harness
            .doc
            .inner()
            .query_selector("#b5-q-step1-b")
            .expect("valid selector")
            .expect("#b5-q-step1-b must exist");
        let doc = harness.doc.inner();
        assert_eq!(
            doc.get_node(choice_a_id)
                .expect("choice A node")
                .element_data()
                .expect("choice A element")
                .attr(blitz_dom::LocalName::from("data-shortcut")),
            Some("A"),
            "expected #b5-q-step1-a data-shortcut=\"A\""
        );
        assert_eq!(
            doc.get_node(choice_b_id)
                .expect("choice B node")
                .element_data()
                .expect("choice B element")
                .attr(blitz_dom::LocalName::from("data-shortcut")),
            Some("B"),
            "expected #b5-q-step1-b data-shortcut=\"B\""
        );
    }

    // 2. Activate Step 1 choice A ("dioxus") via letter shortcut 'a' and click #b5-q-next.
    focus_selector(&mut harness, "#b5-q-step-1");
    send_key_and_pump(&mut harness, Key::Character("a".to_string()), Code::KeyA);

    {
        let choice_a_id = harness
            .doc
            .inner()
            .query_selector("#b5-q-step1-a")
            .expect("valid selector")
            .expect("#b5-q-step1-a must exist");
        let doc = harness.doc.inner();
        let elem = doc
            .get_node(choice_a_id)
            .expect("choice A node")
            .element_data()
            .expect("choice A element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-checked")),
            Some(""),
            "expected #b5-q-step1-a to be checked after shortcut A"
        );
    }

    click_selector(&mut harness, "#b5-q-next");
    advance_frame(&mut harness, 0.05);

    // 3. Verify Step 2 is active, activate choice A ("native"), and submit via #b5-q-submit.
    {
        let step2_id = harness
            .doc
            .inner()
            .query_selector("#b5-q-step-2")
            .expect("valid selector")
            .expect("#b5-q-step-2 must exist");
        let doc = harness.doc.inner();
        let elem = doc
            .get_node(step2_id)
            .expect("step 2 node")
            .element_data()
            .expect("step 2 element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-active")),
            Some(""),
            "expected #b5-q-step-2 to be active after clicking #b5-q-next"
        );
    }

    focus_selector(&mut harness, "#b5-q-step-2");
    send_key_and_pump(&mut harness, Key::Character("a".to_string()), Code::KeyA);
    click_selector(&mut harness, "#b5-q-submit");
    advance_frame(&mut harness, 0.05);

    let result_id = harness
        .doc
        .inner()
        .query_selector("#b5-q-result")
        .expect("valid selector")
        .expect("#b5-q-result must exist");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(result_id).expect("result node");
        let elem = node.element_data().expect("result element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-submitted")),
            Some("true"),
            "expected #b5-q-result data-submitted=\"true\" after #b5-q-submit"
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-answer")),
            Some("framework=dioxus, target=native"),
            "expected #b5-q-result to record submitted answers"
        );
    }
}

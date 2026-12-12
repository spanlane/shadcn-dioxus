#![cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#![allow(non_snake_case)]

use blitz_dom::Document;
use blitz_test_harness::Harness;
use blitz_traits::events::{UiEvent, UiEventData};
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use shadcn_dioxus::sonner::{Toaster, toast as sonner_toast};
use shadcn_dioxus::{
    Button, ButtonVariant, NavigationMenu, NavigationMenuContent, NavigationMenuItem,
    NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger, SHADCN_BASE_CSS,
};

fn mount_native(app: fn() -> Element) -> Harness<DioxusDocument> {
    let opts = blitz_test_harness::HarnessOptions::default();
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

#[component]
fn Ac4HarnessApp() -> Element {
    rsx! {
        style { {SHADCN_BASE_CSS} }
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 16px; align-items: flex-start;",
            Button {
                id: "ac4-toast-trigger",
                variant: ButtonVariant::Outline,
                on_press: move |_| {
                    sonner_toast::success("Wave B3 live toast", None);
                },
                "Show Toast"
            }
            NavigationMenu {
                id: "ac4-nav-menu",
                NavigationMenuList {
                    NavigationMenuItem {
                        value: "getting-started",
                        NavigationMenuTrigger {
                            id: "ac4-nav-trigger",
                            "Getting Started"
                        }
                        NavigationMenuContent {
                            id: "ac4-nav-content",
                            div {
                                style: "padding: 16px; width: 280px;",
                                NavigationMenuLink {
                                    href: "#intro",
                                    active: true,
                                    "Introduction to shadcn-dioxus"
                                }
                            }
                        }
                    }
                }
            }
            Toaster {
                rich_colors: true,
                close_button: true,
            }
        }
    }
}

#[test]
fn blitz_native_ac4_sonner_and_navigation_menu_transitions_and_outline_none() {
    assert!(
        !SHADCN_BASE_CSS.contains("@starting-style"),
        "SHADCN_BASE_CSS must never rely on @starting-style"
    );

    let mut harness = mount_native(Ac4HarnessApp);
    harness.doc.vdom.in_scope(dioxus::core::ScopeId::ROOT, || {
        sonner_toast::dismiss(None);
    });
    drain_polls(&mut harness);

    // 1. Verify <ol data-sonner-toaster> mounts and enforces outline: none on focus in Blitz Stylo.
    let ol_id = harness
        .doc
        .inner()
        .query_selector("ol[data-sonner-toaster]")
        .expect("valid selector")
        .expect("ol[data-sonner-toaster] must exist");
    harness.doc.inner_mut().set_focus_to(ol_id);
    advance_frame(&mut harness, 0.016);
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(ol_id).expect("ol node");
        let style = node.primary_styles().expect("computed Stylo style on ol");
        let outline_style = format!("{:?}", style.slow_clone_outline_style());
        assert!(
            outline_style.to_ascii_lowercase().contains("none"),
            "expected outline-style none on focused 0px-height toaster <ol>, got {outline_style}"
        );
    }

    // 2. Click toast trigger -> verify [data-sonner-toast] mounts with data-mounted="false" -> "true"
    //    across frames and resolves positive Taffy layout bounds.
    click_selector(&mut harness, "#ac4-toast-trigger");
    advance_frame(&mut harness, 0.016);
    advance_frame(&mut harness, 0.05);
    advance_frame(&mut harness, 0.25);

    let toast_id = harness
        .doc
        .inner()
        .query_selector("[data-sonner-toast]")
        .expect("valid selector")
        .expect("sonner toast must mount after trigger click");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(toast_id).expect("toast node");
        let elem = node.element_data().expect("toast element");
        let mounted = elem.attr(blitz_dom::LocalName::from("data-mounted"));
        let state = elem.attr(blitz_dom::LocalName::from("data-state"));
        let toast_type = elem.attr(blitz_dom::LocalName::from("data-type"));
        assert_eq!(mounted, Some("true"), "expected data-mounted=\"true\" after next_frame");
        assert_eq!(state, Some("open"), "expected data-state=\"open\"");
        assert_eq!(toast_type, Some("success"), "expected data-type=\"success\"");
        let layout = node.final_layout();
        assert!(
            layout.size.width > 100.0 && layout.size.height > 20.0,
            "expected non-zero Taffy toast bounds, got {:?}",
            layout.size
        );
    }

    // 3. Click NavigationMenuTrigger -> verify Base UI Positioner > Popup > Viewport > Content
    //    mount with inset positioning (no transform: translate), --available-width, data-popup-open,
    //    positive layout bounds, and NavigationMenuLink preserves data-active="true" (NM-D1 / GAP-08).
    click_selector(&mut harness, "#ac4-nav-trigger");
    advance_frame(&mut harness, 0.05);
    advance_frame(&mut harness, 0.05);

    let trigger_id = harness
        .doc
        .inner()
        .query_selector("#ac4-nav-trigger")
        .expect("valid selector")
        .expect("#ac4-nav-trigger must exist");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(trigger_id).expect("nav trigger node");
        let elem = node.element_data().expect("nav trigger element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("aria-expanded")),
            Some("true"),
            "expected #ac4-nav-trigger aria-expanded=\"true\""
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-popup-open")),
            Some(""),
            "expected #ac4-nav-trigger data-popup-open=\"\""
        );
    }

    let pos_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"navigation-menu-positioner\"]")
        .expect("valid selector")
        .expect("[data-slot=\"navigation-menu-positioner\"] must mount after trigger click");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(pos_id).expect("positioner node");
        let elem = node.element_data().expect("positioner element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-open")),
            Some(""),
            "expected positioner data-open=\"\""
        );
        let style_attr = elem
            .attr(blitz_dom::LocalName::from("style"))
            .unwrap_or_default();
        assert!(
            style_attr.contains("--available-width:")
                && (style_attr.contains("left:") || style_attr.contains("top:")),
            "expected Base UI inset positioning & --available-width on positioner, got `{style_attr}`"
        );
        assert!(
            !style_attr.contains("translate(") && !style_attr.contains("translate3d("),
            "expected Base UI inset positioning without transform translate on positioner, got `{style_attr}`"
        );
    }

    let popup_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"navigation-menu-popup\"]")
        .expect("valid selector")
        .expect("[data-slot=\"navigation-menu-popup\"] must mount after trigger click");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(popup_id).expect("popup node");
        let elem = node.element_data().expect("popup element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-open")),
            Some(""),
            "expected popup data-open=\"\""
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 100.0 && layout.size.height > 10.0,
            "expected non-zero Taffy bounds for nav popup, got {:?}",
            layout.size
        );
    }

    let nav_id = harness
        .doc
        .inner()
        .query_selector("#ac4-nav-content")
        .expect("valid selector")
        .expect("#ac4-nav-content must mount after trigger click");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(nav_id).expect("nav content node");
        let elem = node.element_data().expect("nav content element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-open")),
            Some(""),
            "expected #ac4-nav-content data-open=\"\""
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 100.0 && layout.size.height > 10.0,
            "expected non-zero Taffy bounds for nav content, got {:?}",
            layout.size
        );
    }

    let link_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"navigation-menu-link\"]")
        .expect("valid selector")
        .expect("navigation-menu-link must exist");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(link_id).expect("link node");
        let elem = node.element_data().expect("link element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-active")),
            Some("true"),
            "expected NavigationMenuLink data-active=\"true\" (NM-D1)"
        );
    }

    harness.doc.vdom.in_scope(dioxus::core::ScopeId::ROOT, || {
        sonner_toast::dismiss(None);
    });
}

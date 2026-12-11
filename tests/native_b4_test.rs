#![cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#![allow(non_snake_case)]

use blitz_dom::Document;
use blitz_test_harness::Harness;
use blitz_traits::events::{UiEvent, UiEventData};
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use shadcn_dioxus::{
    Calendar, CalendarDate, Combobox, ComboboxChip, ComboboxChips, ComboboxChipsInput,
    ComboboxContent, ComboboxItem, ComboboxItemData, ComboboxList, ComboboxMode, Command,
    CommandGroup, CommandInput, CommandItem, CommandList, SHADCN_BASE_CSS, Sidebar, SidebarContent,
    SidebarGroup, SidebarGroupContent, SidebarInset, SidebarMenu, SidebarMenuItem,
    SidebarMenuSkeleton, SidebarProvider, SidebarTrigger, use_combobox_anchor,
};

fn mount_native(app: fn() -> Element) -> Harness<DioxusDocument> {
    let mut opts = blitz_test_harness::HarnessOptions::default();
    opts.width = 1280;
    opts.height = 900;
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
fn B4CalendarAndCommandApp() -> Element {
    let target_date = CalendarDate::new(2026, 4, 15).expect("valid calendar date");

    rsx! {
        style { {SHADCN_BASE_CSS} }
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 24px; align-items: flex-start;",
            Calendar {
                id: "b4-calendar",
                default_placeholder: Some(target_date),
                default_value: Some(target_date),
            }
            div {
                style: "width: 320px;",
                Command {
                    id: "b4-command",
                    default_value: "calendar",
                    label: "Command Palette",
                    CommandInput {
                        placeholder: "Type a command...",
                    }
                    CommandList {
                        CommandGroup {
                            heading: "Suggestions",
                            CommandItem {
                                value: "calendar",
                                "Calendar"
                            }
                            CommandItem {
                                value: "search",
                                "Search"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn blitz_native_b4_calendar_and_command_presence_data_selected() {
    let mut harness = mount_native(B4CalendarAndCommandApp);
    advance_frame(&mut harness, 0.016);

    // 1. Verify selected calendar day cell emits presence data-selected="" and positive Taffy bounds.
    let selected_day_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"calendar-day\"][data-value=\"2026-04-15\"]")
        .expect("valid selector")
        .expect("selected calendar day 2026-04-15 must exist");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(selected_day_id).expect("calendar day node");
        let elem = node.element_data().expect("calendar day element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-selected")),
            Some(""),
            "expected presence data-selected=\"\" on selected calendar day"
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on selected calendar day, got {:?}",
            layout.size
        );
    }

    // 2. Verify active CommandItem emits presence data-selected="" and positive Taffy bounds.
    let active_cmd_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"command-item\"][data-value=\"calendar\"]")
        .expect("valid selector")
        .expect("active command item must exist");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(active_cmd_id).expect("command item node");
        let elem = node.element_data().expect("command item element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-selected")),
            Some(""),
            "expected presence data-selected=\"\" on active command item"
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on active command item, got {:?}",
            layout.size
        );
    }

    let inactive_cmd_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"command-item\"][data-value=\"search\"]")
        .expect("valid selector")
        .expect("inactive command item must exist");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(inactive_cmd_id).expect("inactive command item node");
        let elem = node.element_data().expect("inactive command item element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-selected")),
            None,
            "expected inactive command item to omit data-selected"
        );
    }
}

const B4_TEST_UTILITY_CSS: &str = r#"
.flex { display: flex; }
.flex-1 { flex: 1 1 0%; }
.flex-col { flex-direction: column; }
.inline-flex { display: inline-flex; }
.h-4 { height: 1rem; }
.h-8 { height: 2rem; }
.min-h-8 { min-height: 2rem; }
.w-full { width: 100%; }
.cn-combobox-chip { display: inline-flex; height: 22px; align-items: center; padding: 0 6px; }
.cn-sidebar-menu-skeleton-text { height: 1rem; }
"#;

#[component]
fn B4ComboboxMultiselectApp() -> Element {
    let anchor = use_combobox_anchor();

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B4_TEST_UTILITY_CSS} }
        div {
            style: "padding: 24px; width: 360px;",
            Combobox {
                id: "b4-combobox",
                mode: ComboboxMode::Multiple,
                default_values: Some(vec!["rust".into(), "dioxus".into()]),
                default_open: true,
                items: vec![
                    ComboboxItemData::new("rust", "Rust", false),
                    ComboboxItemData::new("dioxus", "Dioxus", false),
                    ComboboxItemData::new("blitz", "Blitz", false),
                ],
                ComboboxChips {
                    anchor: Some(anchor.clone()),
                    ComboboxChip {
                        id: "b4-chip-rust",
                        value: "rust",
                        "Rust"
                    }
                    ComboboxChip {
                        id: "b4-chip-dioxus",
                        value: "dioxus",
                        "Dioxus"
                    }
                    ComboboxChipsInput {
                        placeholder: "Filter frameworks...",
                    }
                }
                ComboboxContent {
                    anchor: Some(anchor),
                    portal_disabled: true,
                    ComboboxList {
                        ComboboxItem {
                            value: "rust",
                            label: "Rust",
                            "Rust"
                        }
                        ComboboxItem {
                            value: "dioxus",
                            label: "Dioxus",
                            "Dioxus"
                        }
                        ComboboxItem {
                            value: "blitz",
                            label: "Blitz",
                            "Blitz"
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn blitz_native_b4_combobox_multiselect_chips_and_data_selected() {
    let mut harness = mount_native(B4ComboboxMultiselectApp);
    advance_frame(&mut harness, 0.016);

    // 1. Verify rendered chips carry data-slot="combobox-chip" and positive Taffy layout bounds.
    for chip_selector in [
        "#b4-chip-rust[data-slot=\"combobox-chip\"]",
        "#b4-chip-dioxus[data-slot=\"combobox-chip\"]",
    ] {
        let chip_id = harness
            .doc
            .inner()
            .query_selector(chip_selector)
            .expect("valid selector")
            .unwrap_or_else(|| panic!("expected chip matching `{chip_selector}`"));
        let doc = harness.doc.inner();
        let node = doc.get_node(chip_id).expect("chip node");
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on `{chip_selector}`, got {:?}",
            layout.size
        );
    }

    // 2. Verify selected combobox items emit presence data-selected="" and unselected omits it.
    for selected_value in ["rust", "dioxus"] {
        let selector = format!("[data-slot=\"combobox-item\"][data-value=\"{selected_value}\"]");
        let item_id = harness
            .doc
            .inner()
            .query_selector(&selector)
            .expect("valid selector")
            .unwrap_or_else(|| panic!("expected combobox item matching `{selector}`"));
        let doc = harness.doc.inner();
        let node = doc.get_node(item_id).expect("combobox item node");
        let elem = node.element_data().expect("combobox item element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-selected")),
            Some(""),
            "expected presence data-selected=\"\" on `{selector}`"
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on `{selector}`, got {:?}",
            layout.size
        );
    }

    let unselected_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"combobox-item\"][data-value=\"blitz\"]")
        .expect("valid selector")
        .expect("unselected combobox item `blitz` must exist");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(unselected_id).expect("unselected item node");
        let elem = node.element_data().expect("unselected item element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-selected")),
            None,
            "expected unselected combobox item `blitz` to omit data-selected"
        );
    }
}

#[component]
fn B4SidebarToggleApp() -> Element {
    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B4_TEST_UTILITY_CSS} }
        SidebarProvider {
            default_open: true,
            Sidebar {
                SidebarContent {
                    SidebarGroup {
                        SidebarGroupContent {
                            SidebarMenu {
                                SidebarMenuItem {
                                    SidebarMenuSkeleton {
                                        seed: Some(0),
                                    }
                                }
                            }
                        }
                    }
                }
            }
            SidebarInset {
                div {
                    style: "padding: 16px;",
                    SidebarTrigger {}
                }
            }
        }
    }
}

#[test]
fn blitz_native_b4_sidebar_toggle_and_deterministic_skeleton() {
    let mut harness = mount_native(B4SidebarToggleApp);
    advance_frame(&mut harness, 0.016);

    // 1. Verify initial desktop Sidebar state is data-state="expanded".
    let sidebar_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"sidebar\"]")
        .expect("valid selector")
        .expect("[data-slot=\"sidebar\"] must exist");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(sidebar_id).expect("sidebar node");
        let elem = node.element_data().expect("sidebar element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-state")),
            Some("expanded"),
            "expected initial sidebar data-state=\"expanded\""
        );
    }

    // 2. Verify deterministic SidebarMenuSkeleton { seed: Some(0) } emits --skeleton-width: 70%.
    let skeleton_text_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"sidebar-menu-skeleton\"] [data-sidebar=\"menu-skeleton-text\"]")
        .expect("valid selector")
        .expect("sidebar menu skeleton text element must exist");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(skeleton_text_id).expect("skeleton text node");
        let elem = node.element_data().expect("skeleton text element");
        let style_attr = elem
            .attr(blitz_dom::LocalName::from("style"))
            .unwrap_or_default();
        assert!(
            style_attr.contains("--skeleton-width: 70%"),
            "expected deterministic --skeleton-width: 70% on seed=0 skeleton, got `{style_attr}`"
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on sidebar skeleton, got {:?}",
            layout.size
        );
    }

    // 3. Click [data-slot="sidebar-trigger"] and verify transition to data-state="collapsed".
    click_selector(&mut harness, "[data-slot=\"sidebar-trigger\"]");
    advance_frame(&mut harness, 0.016);

    let sidebar_after_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"sidebar\"]")
        .expect("valid selector")
        .expect("[data-slot=\"sidebar\"] must still exist after toggle");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(sidebar_after_id).expect("sidebar node");
        let elem = node.element_data().expect("sidebar element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-state")),
            Some("collapsed"),
            "expected sidebar data-state=\"collapsed\" after clicking [data-slot=\"sidebar-trigger\"]"
        );
    }
}

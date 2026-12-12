#![cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#![allow(non_snake_case)]

use blitz_dom::util::ToColorColor;
use blitz_dom::{Document, NodeId};
use blitz_test_harness::Harness;
use blitz_traits::SmolStr;
use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent, UiEventData};
use dioxus::prelude::keyboard_types::{Code, Key, Location, Modifiers, NamedKey};
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use shadcn_dioxus::icons::{ArrowDown, Check, ChevronDown, ChevronLeft, Star};
use shadcn_dioxus::sonner::{Toaster, toast as sonner_toast};
use shadcn_dioxus::toast::toast as base_toast;
use shadcn_dioxus::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger, Alert, AlertAction,
    AlertDescription, AlertTitle, Badge, BadgeVariant, BarChart, Button, ButtonGroup,
    ButtonVariant, Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader,
    CardTitle, Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious,
    ChartConfig, ChartContainer, ChartDatum, Checkbox, CheckedState, DataTable, DataTableColumn,
    DateField,
    DateFieldInput, DateFieldLabel, Drawer, DrawerClose, DrawerContent, DrawerHeader, DrawerTitle,
    DrawerTrigger, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
    Empty, EmptyDescription, EmptyHeader, EmptyTitle, Field, FieldContent, FieldDescription,
    FieldLabel, InputGroup, InputGroupAddon, InputGroupTextarea, Item, ItemContent,
    ItemDescription, ItemTitle, Meter, Progress, Questionnaire, QuestionnaireChoice,
    QuestionnaireChoiceDefinition, QuestionnaireChoices, QuestionnaireItem,
    QuestionnaireItemDefinition, QuestionnaireTitle, RadioGroup, RadioGroupItem, RatingGroup,
    ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup, RowIdFn,
    SHADCN_BASE_CSS, Sheet, SheetClose, SheetContent, SheetDescription, SheetHeader, SheetSide,
    SheetTitle, SheetTrigger, Sidebar, SidebarContent, SidebarInset, SidebarProvider, Switch, Tabs,
    TabsContent, TabsList, TabsTrigger, TimeField, TimeFieldInput, TimeFieldLabel, ToastOptions,
    ToastPriority, ToastToaster, Toolbar, ToolbarButton,
};

const PRETENDARD_CSS: &str = include_str!("../assets/pretendard.css");

const PARITY_TEST_UTILITY_CSS: &str = r#"
* { box-sizing: border-box; }
button { min-width: 32px; min-height: 28px; padding: 4px 10px; }
textarea { min-width: 120px; min-height: 44px; padding: 4px 8px; }
.flex { display: flex; }
.inline-flex { display: inline-flex; }
.flex-col { flex-direction: column; }
.flex-row { flex-direction: row; }
.flex-1 { flex: 1 1 0%; }
.grid { display: grid; }
.block { display: block; }
.relative { position: relative; }
.absolute { position: absolute; }
.overflow-hidden { overflow: hidden; }
.w-full { width: 100%; }
.h-full { height: 100%; }
.w-fit { width: fit-content; }
.h-2 { height: 8px; }
.h-8 { height: 32px; }
.h-9 { height: 36px; }
.min-h-8 { min-height: 32px; }
.size-4 { width: 16px; height: 16px; display: inline-block; }
.size-5 { width: 20px; height: 20px; display: inline-block; }
[data-parity-card] { display: block; width: 100%; padding: 6px; }
[data-slot="checkbox"] {
    width: 18px;
    height: 18px;
    min-width: 18px;
    min-height: 18px;
    padding: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
}
[data-slot="switch"] {
    width: 36px;
    height: 20px;
    min-width: 36px;
    min-height: 20px;
    padding: 0;
    display: inline-flex;
    align-items: center;
}
[data-slot="radio-group-item"] {
    width: 18px;
    height: 18px;
    min-width: 18px;
    min-height: 18px;
    padding: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
}
[data-slot="progress"],
[data-slot="meter"] {
    width: 100%;
    height: 8px;
    min-height: 8px;
    display: flex;
}
[data-slot="chart"] {
    position: relative;
    width: 320px;
    height: 180px;
    display: flex;
    flex-direction: column;
}
[data-slot="chart-bar"] {
    position: relative;
    width: 100%;
    height: 150px;
}
[data-slot="chart"] svg {
    display: block;
    width: 100%;
    height: 100%;
}
.cn-drawer-popup { width: 100%; min-height: 140px; padding: 12px; }
.cn-drawer-content-base { width: 100%; min-height: 120px; }
.cn-toast { width: 320px; min-height: 56px; padding: 12px; }
.cn-resizable-handle { width: 8px; height: 100%; flex-shrink: 0; }
.cn-questionnaire-choice { position: relative; display: flex; min-height: 32px; padding: 6px 10px; }
.cn-questionnaire-choice-input { position: absolute; inset: 0; width: 100%; height: 100%; }
.cn-menu-translucent { min-width: 140px; padding: 6px; }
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

fn focus_selector(harness: &mut Harness<DioxusDocument>, selector: &str) -> NodeId {
    let node_id = harness
        .doc
        .inner()
        .query_selector(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("expected node matching `{selector}`"));
    harness.doc.inner_mut().set_focus_to(node_id);
    advance_frame(harness, 0.016);
    node_id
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

fn computed_bg_and_fg_srgb(
    harness: &Harness<DioxusDocument>,
    selector: &str,
) -> ([f32; 4], [f32; 4]) {
    let doc = harness.doc.inner();
    let node_id = doc
        .query_selector(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("expected node matching `{selector}`"));
    let node = doc.get_node(node_id).expect("node exists");
    let style = node
        .primary_styles()
        .unwrap_or_else(|| panic!("expected Stylo primary_styles on `{selector}`"));
    let current_color = style.slow_clone_color();
    let fg = current_color.as_color_color().components;
    let bg = style
        .get_background()
        .background_color
        .resolve_to_absolute(&current_color)
        .as_color_color()
        .components;
    (bg, fg)
}

fn assert_finite_opaque_srgb(label: &str, rgba: [f32; 4]) {
    assert!(
        rgba.iter().all(|c| c.is_finite()),
        "expected finite sRGB channels for {label}, got {rgba:?}"
    );
    assert!(
        rgba[3] > 0.5,
        "expected opaque/legible alpha > 0.5 for {label}, got {rgba:?}"
    );
}

fn rgb_l1_distance(a: [f32; 4], b: [f32; 4]) -> f32 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()
}

// ---------------------------------------------------------------------------
// 1. Zero-Layout-Collapse Matrix (Waves B1-B6 + Wave M + :has() Mitigations)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
struct ParityRow {
    id: &'static str,
    name: &'static str,
    status: &'static str,
}

fn parity_row_id(row: &ParityRow) -> String {
    row.id.to_string()
}

fn parity_row_name(row: &ParityRow) -> String {
    row.name.to_string()
}

fn parity_row_status(row: &ParityRow) -> String {
    row.status.to_string()
}

#[component]
fn ParityMatrixApp() -> Element {
    let chart_config = ChartConfig::new().with_series("desktop", "Desktop", "var(--chart-1)");
    let chart_data = vec![
        ChartDatum::new("Jan").with_value("desktop", 120.0),
        ChartDatum::new("Feb").with_value("desktop", 180.0),
    ];

    let rows = vec![
        ParityRow {
            id: "r1",
            name: "Alpha",
            status: "ready",
        },
        ParityRow {
            id: "r2",
            name: "Beta",
            status: "verified",
        },
    ];
    let columns = vec![
        DataTableColumn::new("name", "Name", parity_row_name),
        DataTableColumn::new("status", "Status", parity_row_status),
    ];

    let q_items = vec![
        QuestionnaireItemDefinition::new("host")
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("native"),
                QuestionnaireChoiceDefinition::new("web"),
            ]),
    ];

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {PRETENDARD_CSS} }
        style { {PARITY_TEST_UTILITY_CSS} }
        div {
            style: "padding: 12px; display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; width: 1240px;",

            // Placed near top of viewport so pointer hit-testing is strictly inside 1280x900.
            div {
                "data-parity-card": "drawer",
                Drawer {
                    id: "parity-drawer",
                    DrawerTrigger {
                        id: "parity-drawer-trigger",
                        "Open Parity Drawer"
                    }
                    DrawerContent {
                        id: "parity-drawer-content",
                        portal_disabled: true,
                        DrawerHeader {
                            DrawerTitle { "Parity Drawer" }
                        }
                        DrawerClose { "Close" }
                    }
                }
            }

            div {
                "data-parity-card": "card",
                Card {
                    has_footer: true,
                    CardHeader {
                        has_action: true,
                        has_description: true,
                        CardTitle { "Card Title" }
                        CardDescription { "Card description" }
                        CardAction { Badge { "New" } }
                    }
                    CardContent { "Card body" }
                    CardFooter { "Card footer" }
                }
            }

            div {
                "data-parity-card": "input-group",
                InputGroup {
                    has_textarea: true,
                    InputGroupAddon { "Note" }
                    InputGroupTextarea { placeholder: "Parity textarea" }
                }
            }

            div {
                "data-parity-card": "field",
                Field {
                    has_content: true,
                    FieldLabel {
                        has_field: true,
                        "Username"
                    }
                    FieldContent {
                        FieldDescription { "Public handle" }
                    }
                }
            }

            div {
                "data-parity-card": "button-group",
                ButtonGroup {
                    nested: true,
                    Button { variant: ButtonVariant::Outline, "Left" }
                    Button { variant: ButtonVariant::Outline, "Right" }
                }
            }

            div {
                "data-parity-card": "item",
                Item {
                    ItemContent {
                        ItemTitle { "Item Title" }
                        ItemDescription { "Item details" }
                    }
                }
            }

            div {
                "data-parity-card": "empty",
                Empty {
                    EmptyHeader {
                        EmptyTitle { "No records" }
                        EmptyDescription { "Create your first entry." }
                    }
                }
            }

            div {
                "data-parity-card": "alert",
                Alert {
                    has_icon: true,
                    has_action: true,
                    Check {}
                    AlertTitle { "Status" }
                    AlertDescription { "All systems operational." }
                    AlertAction { Button { variant: ButtonVariant::Ghost, "Ack" } }
                }
            }

            div {
                "data-parity-card": "badge",
                Badge {
                    variant: BadgeVariant::Secondary,
                    icon_start: true,
                    "Parity Badge"
                }
            }

            div {
                "data-parity-card": "button",
                Button { variant: ButtonVariant::Default, "Primary Action" }
            }

            div {
                "data-parity-card": "checkbox",
                Checkbox { default_checked: CheckedState::Checked }
            }

            div {
                "data-parity-card": "switch",
                Switch { default_checked: true }
            }

            div {
                "data-parity-card": "radio-group",
                RadioGroup {
                    default_value: "a",
                    RadioGroupItem { value: "a" }
                    RadioGroupItem { value: "b" }
                }
            }

            div {
                "data-parity-card": "tabs",
                Tabs {
                    default_value: "overview",
                    TabsList {
                        TabsTrigger { value: "overview", "Overview" }
                        TabsTrigger { value: "details", "Details" }
                    }
                    TabsContent { value: "overview", "Overview panel" }
                }
            }

            div {
                "data-parity-card": "accordion",
                Accordion {
                    default_value: "item-1",
                    AccordionItem {
                        value: "item-1",
                        AccordionTrigger { "Section 1" }
                        AccordionContent { "Accordion content" }
                    }
                }
            }

            div {
                "data-parity-card": "progress",
                Progress { value: Some(65.0) }
            }

            div {
                "data-parity-card": "sidebar",
                style: "height: 110px; overflow: hidden;",
                SidebarProvider {
                    has_inset: true,
                    default_open: true,
                    Sidebar {
                        SidebarContent { "Nav" }
                    }
                    SidebarInset { "Inset" }
                }
            }

            div {
                "data-parity-card": "meter",
                Meter { value: 72.0, min: 0.0, max: 100.0 }
            }

            div {
                "data-parity-card": "toolbar",
                Toolbar {
                    ToolbarButton { "Bold" }
                    ToolbarButton { "Italic" }
                }
            }

            div {
                "data-parity-card": "rating-group",
                RatingGroup { default_value: Some(4.0), max: 5 }
            }

            div {
                "data-parity-card": "date-field",
                DateField {
                    DateFieldLabel { "Date" }
                    DateFieldInput {}
                }
            }

            div {
                "data-parity-card": "time-field",
                TimeField {
                    TimeFieldLabel { "Time" }
                    TimeFieldInput {}
                }
            }

            div {
                "data-parity-card": "resizable",
                style: "height: 80px;",
                ResizablePanelGroup {
                    orientation: ResizableOrientation::Horizontal,
                    default_layout: Some(vec![50.0, 50.0]),
                    ResizablePanel { default_size: Some(50.0), "Left" }
                    ResizableHandle { with_handle: true }
                    ResizablePanel { default_size: Some(50.0), "Right" }
                }
            }

            div {
                "data-parity-card": "carousel",
                Carousel {
                    CarouselContent {
                        CarouselItem { index: Some(0), "Slide 1" }
                        CarouselItem { index: Some(1), "Slide 2" }
                    }
                    CarouselPrevious {}
                    CarouselNext {}
                }
            }

            div {
                "data-parity-card": "questionnaire",
                Questionnaire {
                    items: Some(q_items),
                    QuestionnaireItem {
                        name: "host",
                        required: true,
                        QuestionnaireTitle { "Host?" }
                        QuestionnaireChoices {
                            QuestionnaireChoice { value: "native", "Blitz Native" }
                            QuestionnaireChoice { value: "web", "WASM Web" }
                        }
                    }
                }
            }

            div {
                "data-parity-card": "chart",
                ChartContainer {
                    id: "parity-bar",
                    config: chart_config,
                    data: chart_data.clone(),
                    BarChart { data: chart_data }
                }
            }

            div {
                "data-parity-card": "data-table",
                DataTable::<ParityRow> {
                    data: rows,
                    columns: columns,
                    row_id: RowIdFn(parity_row_id),
                    page_size: 2,
                }
            }
        }
    }
}

#[test]
fn blitz_native_parity_zero_layout_collapse_matrix() {
    let mut harness = mount_native(ParityMatrixApp);
    advance_frame(&mut harness, 0.016);

    let expected_cards = [
        "drawer",
        "card",
        "input-group",
        "field",
        "button-group",
        "item",
        "empty",
        "alert",
        "badge",
        "button",
        "checkbox",
        "switch",
        "radio-group",
        "tabs",
        "accordion",
        "progress",
        "sidebar",
        "meter",
        "toolbar",
        "rating-group",
        "date-field",
        "time-field",
        "resizable",
        "carousel",
        "questionnaire",
        "chart",
        "data-table",
    ];

    {
        let doc = harness.doc.inner();
        let all_cards = doc
            .query_selector_all("[data-parity-card]")
            .expect("valid card selector");
        assert_eq!(
            all_cards.len(),
            expected_cards.len(),
            "expected {} parity cards in matrix, found {}",
            expected_cards.len(),
            all_cards.len()
        );

        for name in expected_cards {
            let sel = format!("[data-parity-card=\"{name}\"]");
            let card_id = doc
                .query_selector(&sel)
                .expect("valid selector")
                .unwrap_or_else(|| panic!("expected parity card `{sel}` to exist"));
            let layout = doc.get_node(card_id).expect("card node").final_layout();
            assert!(
                layout.size.width > 0.0 && layout.size.height > 0.0,
                "parity card `{name}` collapsed in Taffy layout: {:?}",
                layout.size
            );
        }

        let expected_slots = [
            "card",
            "input-group",
            "field",
            "button-group",
            "item",
            "empty",
            "alert",
            "badge",
            "button",
            "checkbox",
            "switch",
            "radio-group",
            "tabs",
            "accordion",
            "progress",
            "sidebar-wrapper",
            "sidebar",
            "meter",
            "toolbar",
            "rating-group",
            "date-field",
            "time-field",
            "resizable-panel-group",
            "carousel",
            "questionnaire",
            "chart",
            "data-table",
        ];

        for slot in expected_slots {
            let sel = format!("[data-slot=\"{slot}\"]");
            let node_id = doc
                .query_selector(&sel)
                .expect("valid slot selector")
                .unwrap_or_else(|| panic!("expected component root `{sel}` to mount"));
            let layout = doc.get_node(node_id).expect("slot node").final_layout();
            assert!(
                layout.size.width > 0.0 && layout.size.height > 0.0,
                "component root `{sel}` collapsed in Taffy layout: {:?}",
                layout.size
            );
        }
    }

    // Open Drawer via trigger click and assert its content mounts with positive Taffy bounds.
    click_selector(&mut harness, "#parity-drawer-trigger");
    advance_frame(&mut harness, 0.05);

    let drawer_content_id = harness
        .doc
        .inner()
        .query_selector("#parity-drawer-content")
        .expect("valid drawer content selector")
        .expect("#parity-drawer-content must mount after clicking #parity-drawer-trigger");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(drawer_content_id).expect("drawer popup node");
        let elem = node.element_data().expect("drawer popup element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-slot")),
            Some("drawer-popup"),
            "expected #parity-drawer-content data-slot=\"drawer-popup\""
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-open")),
            Some(""),
            "expected #parity-drawer-content data-open=\"\""
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on #parity-drawer-content, got {:?}",
            layout.size
        );
    }
}

// ---------------------------------------------------------------------------
// 2. Dark Mode OKLCH Color Shift
// ---------------------------------------------------------------------------

#[component]
fn ParityDarkModeApp() -> Element {
    let mut dark = use_signal(|| false);

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {PARITY_TEST_UTILITY_CSS} }
        div {
            id: "parity-theme-root",
            class: if dark() { "dark" } else { "" },
            "data-theme": if dark() { "dark" } else { "light" },
            style: "background-color: var(--background); color: var(--foreground); padding: 16px;",
            Button {
                id: "parity-dark-toggle",
                variant: ButtonVariant::Outline,
                on_press: move |_| dark.toggle(),
                "Toggle Dark Mode"
            }
            p { "Theme parity sample text" }
        }
    }
}

#[test]
fn blitz_native_parity_dark_mode_oklch_color_shift() {
    let mut harness = mount_native(ParityDarkModeApp);
    advance_frame(&mut harness, 0.016);

    let (light_bg, light_fg) = computed_bg_and_fg_srgb(&harness, "#parity-theme-root");
    assert_finite_opaque_srgb("light --background", light_bg);
    assert_finite_opaque_srgb("light --foreground", light_fg);

    click_selector(&mut harness, "#parity-dark-toggle");
    advance_frame(&mut harness, 0.05);

    {
        let doc = harness.doc.inner();
        let root_id = doc
            .query_selector("#parity-theme-root")
            .expect("valid selector")
            .expect("#parity-theme-root must exist");
        let elem = doc
            .get_node(root_id)
            .expect("root node")
            .element_data()
            .expect("root element");
        let class_attr = elem
            .attr(blitz_dom::LocalName::from("class"))
            .unwrap_or_default();
        assert!(
            class_attr.split_whitespace().any(|c| c == "dark"),
            "expected .dark class on #parity-theme-root after toggle, got `{class_attr}`"
        );
    }

    let (dark_bg, dark_fg) = computed_bg_and_fg_srgb(&harness, "#parity-theme-root");
    assert_finite_opaque_srgb("dark --background", dark_bg);
    assert_finite_opaque_srgb("dark --foreground", dark_fg);

    let bg_shift = rgb_l1_distance(light_bg, dark_bg);
    let fg_shift = rgb_l1_distance(light_fg, dark_fg);
    assert!(
        bg_shift > 0.3,
        "expected measurable light->dark background shift from OKLCH tokens, light={light_bg:?}, dark={dark_bg:?}, delta={bg_shift}"
    );
    assert!(
        fg_shift > 0.3,
        "expected measurable light->dark foreground shift from OKLCH tokens, light={light_fg:?}, dark={dark_fg:?}, delta={fg_shift}"
    );
}

// ---------------------------------------------------------------------------
// 3. Focus-Ring Visibility & Sonner Toaster outline: none Invariant
// ---------------------------------------------------------------------------

#[component]
fn ParityFocusRingApp() -> Element {
    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {PARITY_TEST_UTILITY_CSS} }
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 16px; align-items: flex-start;",
            Button {
                id: "parity-focus-btn",
                variant: ButtonVariant::Outline,
                "Focus Parity Button"
            }
            Toaster {}
        }
    }
}

#[test]
fn blitz_native_parity_focus_ring_visibility() {
    let mut harness = mount_native(ParityFocusRingApp);
    advance_frame(&mut harness, 0.016);

    // Send Tab to reinforce keyboard focus-visible modality, then focus #parity-focus-btn.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    let btn_id = focus_selector(&mut harness, "#parity-focus-btn");

    {
        let doc = harness.doc.inner();
        assert_eq!(
            doc.active_focus_node_id(),
            Some(btn_id),
            "expected active focus node to equal #parity-focus-btn"
        );
        assert!(
            doc.is_focus_visible(btn_id),
            "expected #parity-focus-btn to match :focus-visible under keyboard modality"
        );
        let node = doc.get_node(btn_id).expect("button node");
        let style = node
            .primary_styles()
            .expect("computed Stylo style on #parity-focus-btn");
        let outline_style = format!("{:?}", style.slow_clone_outline_style());
        let outline_width_px = style.get_outline().outline_width.0.to_f64_px();
        assert!(
            !outline_style.to_ascii_lowercase().contains("none"),
            "expected visible non-None outline-style on focused #parity-focus-btn, got {outline_style}"
        );
        assert!(
            outline_width_px > 0.0,
            "expected outline-width > 0px on focused #parity-focus-btn, got {outline_width_px}"
        );
    }

    // Verify ol[data-sonner-toaster] retains outline: none when focused (native_ac4_test invariant).
    let ol_id = focus_selector(&mut harness, "ol[data-sonner-toaster]");
    {
        let doc = harness.doc.inner();
        assert_eq!(
            doc.active_focus_node_id(),
            Some(ol_id),
            "expected active focus node to equal ol[data-sonner-toaster]"
        );
        let node = doc.get_node(ol_id).expect("toaster ol node");
        let style = node
            .primary_styles()
            .expect("computed Stylo style on ol[data-sonner-toaster]");
        let outline_style = format!("{:?}", style.slow_clone_outline_style());
        assert!(
            outline_style.to_ascii_lowercase().contains("none"),
            "expected outline-style none on focused ol[data-sonner-toaster], got {outline_style}"
        );
    }
}

// ---------------------------------------------------------------------------
// 4. Sonner Toast Mount & Translucent Menu Surface Legibility
// ---------------------------------------------------------------------------

#[component]
fn ParityToastAndMenuApp() -> Element {
    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {COMPILED_NOVA_PARITY_CSS} }
        style { {PARITY_TEST_UTILITY_CSS} }
        div {
            class: "style-nova menu-translucent",
            style: "padding: 24px; display: flex; flex-direction: column; gap: 16px; align-items: flex-start;",
            Button {
                id: "parity-toast-btn",
                variant: ButtonVariant::Outline,
                on_press: move |_| {
                    sonner_toast::success("Wave E parity toast", None);
                },
                "Show Parity Toast"
            }
            Button {
                id: "parity-base-toast-btn",
                variant: ButtonVariant::Outline,
                on_press: move |_| {
                    let _ = base_toast().error(
                        "Base UI parity toast",
                        Some(ToastOptions {
                            description: Some("Isolated Base UI toast stack".to_string()),
                            priority: ToastPriority::High,
                            ..Default::default()
                        }),
                    );
                },
                "Show Base UI Toast"
            }
            DropdownMenu {
                DropdownMenuTrigger {
                    id: "parity-translucent-menu-trigger",
                    "Open Translucent Menu"
                }
                DropdownMenuContent {
                    id: "parity-translucent-menu-content",
                    portal_disabled: true,
                    DropdownMenuItem { "Profile" }
                    DropdownMenuItem { "Settings" }
                }
            }
            Toaster {}
            ToastToaster { portal_disabled: true }
        }
    }
}

#[test]
fn blitz_native_parity_toast_and_translucent_menu_legibility() {
    let mut harness = mount_native(ParityToastAndMenuApp);
    harness.doc.vdom.in_scope(dioxus::core::ScopeId::ROOT, || {
        sonner_toast::dismiss(None);
        base_toast().close(None);
    });
    drain_polls(&mut harness);

    // 1. Trigger Sonner toast and verify ol[data-sonner-toaster] + [data-sonner-toast] parity
    //    with zero cross-interference into Base UI [data-slot="toast"].
    click_selector(&mut harness, "#parity-toast-btn");
    advance_frame(&mut harness, 0.016);
    advance_frame(&mut harness, 0.05);
    advance_frame(&mut harness, 0.25);

    let sonner_ol_id = harness
        .doc
        .inner()
        .query_selector("ol[data-sonner-toaster]")
        .expect("valid selector")
        .expect("ol[data-sonner-toaster] must exist");
    assert!(
        harness.doc.inner().get_node(sonner_ol_id).is_some(),
        "expected mounted ol[data-sonner-toaster]"
    );

    let toast_id = harness
        .doc
        .inner()
        .query_selector("[data-sonner-toast]")
        .expect("valid selector")
        .expect("[data-sonner-toast] must mount after clicking #parity-toast-btn");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(toast_id).expect("toast node");
        let elem = node.element_data().expect("toast element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-mounted")),
            Some("true"),
            "expected [data-sonner-toast] data-mounted=\"true\""
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-state")),
            Some("open"),
            "expected [data-sonner-toast] data-state=\"open\""
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 80.0 && layout.size.height > 18.0,
            "expected positive Taffy layout bounds (>80x18) on [data-sonner-toast], got {:?}",
            layout.size
        );
        assert!(
            doc.query_selector("[data-slot=\"toast\"]")
                .expect("valid selector")
                .is_none(),
            "Sonner toast dispatch must not fire into Base UI ToastToaster"
        );
    }

    // 1b. Trigger Base UI Toast alongside Sonner and verify isolation & zero data-sonner-toast attrs.
    click_selector(&mut harness, "#parity-base-toast-btn");
    advance_frame(&mut harness, 0.016);
    advance_frame(&mut harness, 0.05);

    let base_toast_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"toast\"]")
        .expect("valid selector")
        .expect("[data-slot=\"toast\"] must mount after clicking #parity-base-toast-btn");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(base_toast_id).expect("base toast node");
        let elem = node.element_data().expect("base toast element");
        assert!(
            elem.attr(blitz_dom::LocalName::from("data-sonner-toast"))
                .is_none(),
            "Base UI [data-slot=\"toast\"] must never emit data-sonner-toast"
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-type")),
            Some("error"),
            "expected Base UI toast data-type=\"error\""
        );
        let sonner_count = doc
            .query_selector_all("[data-sonner-toast]")
            .expect("valid selector")
            .len();
        assert_eq!(
            sonner_count, 1,
            "Base UI toast dispatch must not add entries to Sonner toaster"
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 80.0 && layout.size.height > 18.0,
            "expected positive Taffy layout bounds on Base UI [data-slot=\"toast\"], got {:?}",
            layout.size
        );
    }

    // 2. Open DropdownMenu and verify .cn-menu-translucent opaque fallback + positive bounds.
    click_selector(&mut harness, "#parity-translucent-menu-trigger");
    advance_frame(&mut harness, 0.05);

    let menu_id = harness
        .doc
        .inner()
        .query_selector("#parity-translucent-menu-content")
        .expect("valid selector")
        .expect("#parity-translucent-menu-content must mount after clicking trigger");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(menu_id).expect("menu content node");
        let elem = node.element_data().expect("menu content element");
        let class_attr = elem
            .attr(blitz_dom::LocalName::from("class"))
            .unwrap_or_default();
        assert!(
            class_attr
                .split_whitespace()
                .any(|c| c == "cn-menu-translucent"),
            "expected .cn-menu-translucent class on #parity-translucent-menu-content, got `{class_attr}`"
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 40.0 && layout.size.height > 20.0,
            "expected positive Taffy layout bounds (>40x20) on #parity-translucent-menu-content, got {:?}",
            layout.size
        );
    }

    let (menu_bg, _menu_fg) =
        computed_bg_and_fg_srgb(&harness, "#parity-translucent-menu-content");
    assert_finite_opaque_srgb(".cn-menu-translucent background", menu_bg);

    harness.doc.vdom.in_scope(dioxus::core::ScopeId::ROOT, || {
        sonner_toast::dismiss(None);
        base_toast().close(None);
    });
}

// ---------------------------------------------------------------------------
// 5. Inline SVG Lucide Icons (usvg Dual-Host Contract)
// ---------------------------------------------------------------------------

#[component]
fn ParityIconsApp() -> Element {
    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {PARITY_TEST_UTILITY_CSS} }
        div {
            id: "parity-icons-strip",
            style: "padding: 24px; display: flex; gap: 12px; align-items: center; color: oklch(0.556 0 0);",
            ArrowDown { style: "width: 16px; height: 16px; color: oklch(0.556 0 0);" }
            Check { style: "width: 16px; height: 16px;" }
            ChevronDown { style: "width: 16px; height: 16px;" }
            ChevronLeft { style: "width: 16px; height: 16px;" }
            Star { style: "width: 16px; height: 16px;" }
        }
    }
}

#[test]
fn blitz_native_parity_inline_svg_usvg_icons() {
    let mut harness = mount_native(ParityIconsApp);
    advance_frame(&mut harness, 0.016);

    let doc = harness.doc.inner();
    let svg_ids = doc
        .query_selector_all("#parity-icons-strip svg")
        .expect("valid svg selector");
    assert_eq!(
        svg_ids.len(),
        5,
        "expected 5 rendered Lucide <svg> icon nodes, found {}",
        svg_ids.len()
    );

    for (idx, svg_id) in svg_ids.into_iter().enumerate() {
        let node = doc.get_node(svg_id).expect("svg node");
        let elem = node.element_data().expect("svg element");
        let view_box = elem
            .attr(blitz_dom::LocalName::from("viewBox"))
            .or_else(|| elem.attr(blitz_dom::LocalName::from("viewbox")));
        assert_eq!(
            view_box,
            Some("0 0 24 24"),
            "expected viewBox=\"0 0 24 24\" on icon #{idx}"
        );
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("stroke")),
            Some("currentColor"),
            "expected stroke=\"currentColor\" on icon #{idx}"
        );
        let source = node.svg_source();
        assert!(
            !source.contains(r#"stroke="oklch("#) && !source.contains(r#"stroke="oklab("#),
            "expected legacy sRGB currentColor serialization on icon #{idx}, got: {source}"
        );
        assert!(
            source.contains(r#"stroke="rgb("#) || source.contains(r#"stroke="rgba("#),
            "expected legacy rgb()/rgba() stroke attribute on icon #{idx}, got: {source}"
        );
        let Some(blitz_dom::node::ImageData::Svg(svg)) = elem.image_data() else {
            panic!("expected parsed ImageData::Svg on icon #{idx}");
        };
        assert!(
            svg.tree.root().has_children(),
            "expected non-empty parsed usvg tree on icon #{idx}, source: {source}"
        );
        let stroke_bbox = svg.tree.root().stroke_bounding_box().unwrap_or_else(|| {
            panic!(
                "expected visible stroked path in parsed usvg tree on icon #{idx}, source: {source}"
            )
        });
        assert!(
            stroke_bbox.width() > 0.0 && stroke_bbox.height() > 0.0,
            "expected non-zero stroked path bounds on icon #{idx}, got {stroke_bbox:?}"
        );
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy/usvg layout bounds on icon #{idx}, got {:?}",
            layout.size
        );
    }
}

// ---------------------------------------------------------------------------
// 6. Pretendard Font Bounds & OKLCH Semantic Token Resolution
// ---------------------------------------------------------------------------

#[component]
fn ParityPretendardAndTokensApp() -> Element {
    rsx! {
        style { {PRETENDARD_CSS} }
        style { {SHADCN_BASE_CSS} }
        style { {PARITY_TEST_UTILITY_CSS} }
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            p {
                id: "parity-pretendard-latin",
                style: "font-family: \"Pretendard\", sans-serif; font-size: 16px; line-height: 24px;",
                "Wave E Pretendard Native Typography Parity"
            }
            p {
                id: "parity-pretendard-korean",
                style: "font-family: \"Pretendard\", sans-serif; font-size: 16px; line-height: 24px;",
                "프리텐다드 네이티브 렌더링 검증"
            }
            div {
                style: "display: flex; gap: 8px;",
                div {
                    id: "token-background",
                    style: "width: 32px; height: 32px; background-color: var(--background);",
                }
                div {
                    id: "token-foreground",
                    style: "width: 32px; height: 32px; background-color: var(--foreground);",
                }
                div {
                    id: "token-primary",
                    style: "width: 32px; height: 32px; background-color: var(--primary);",
                }
                div {
                    id: "token-destructive",
                    style: "width: 32px; height: 32px; background-color: var(--destructive);",
                }
                div {
                    id: "token-card",
                    style: "width: 32px; height: 32px; background-color: var(--card);",
                }
                div {
                    id: "token-popover",
                    style: "width: 32px; height: 32px; background-color: var(--popover);",
                }
            }
        }
    }
}

#[test]
fn blitz_native_parity_pretendard_font_and_oklch_tokens() {
    let mut harness = mount_native(ParityPretendardAndTokensApp);
    advance_frame(&mut harness, 0.016);

    for text_sel in ["#parity-pretendard-latin", "#parity-pretendard-korean"] {
        let doc = harness.doc.inner();
        let node_id = doc
            .query_selector(text_sel)
            .expect("valid text selector")
            .unwrap_or_else(|| panic!("expected `{text_sel}` to mount"));
        let layout = doc.get_node(node_id).expect("text node").final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Parley/Taffy bounds for Pretendard text `{text_sel}`, got {:?}",
            layout.size
        );
    }

    for (token_name, sel) in [
        ("--background", "#token-background"),
        ("--foreground", "#token-foreground"),
        ("--primary", "#token-primary"),
        ("--destructive", "#token-destructive"),
        ("--card", "#token-card"),
        ("--popover", "#token-popover"),
    ] {
        let (bg, _fg) = computed_bg_and_fg_srgb(&harness, sel);
        assert_finite_opaque_srgb(token_name, bg);
    }
}

/// Self-contained verbatim Tailwind v4 compiled rules from `style-nova.css` and `tailwind.css`
/// for `.cn-dropdown-menu-content`, `.cn-menu-translucent`, and `.cn-sheet-content` so tests do
/// not depend on gitignored `site/assets/{tailwind,styles/style-*}.css` build artifacts.
const COMPILED_NOVA_PARITY_CSS: &str = r#"
.style-nova .cn-dropdown-menu-content {
    min-width: calc(var(--spacing, .25rem) * 32);
    border-radius: var(--radius);
    background-color: var(--popover);
    padding: var(--spacing, .25rem);
    color: var(--popover-foreground);
}
.style-nova .cn-menu-translucent:is(.menu-translucent *) {
    background-color: var(--popover);
    position: relative;
    animation: none !important;
}
@supports (color: color-mix(in lab, red, red)) {
    .style-nova .cn-menu-translucent:is(.menu-translucent *) {
        background-color: color-mix(in oklab, var(--popover) 70%, transparent);
    }
}
.style-nova .cn-sheet-content {
    z-index: 50;
    gap: calc(var(--spacing, .25rem) * 4);
    background-color: var(--popover);
    font-size: var(--text-sm, .875rem);
    color: var(--popover-foreground);
    transition-property: color, background-color, border-color, outline-color, text-decoration-color, fill, stroke, opacity, box-shadow, transform, translate, scale, rotate, filter, backdrop-filter, display, content-visibility, overlay, pointer-events;
    transition-timing-function: var(--tw-ease, cubic-bezier(.4, 0, .2, 1));
    transition-duration: var(--tw-duration, .15s);
    --tw-duration: .2s;
    --tw-ease: var(--ease-in-out, cubic-bezier(.4, 0, .2, 1));
    transition-duration: .2s;
    transition-timing-function: var(--ease-in-out, cubic-bezier(.4, 0, .2, 1));
    background-clip: padding-box;
    flex-direction: column;
    display: flex;
    position: fixed;
}
.style-nova .cn-sheet-content[data-side=right] {
    inset-block: 0;
    width: 75%;
    max-width: var(--container-sm, 24rem);
    height: 100%;
    right: 0;
}
.data-open\:animate-in:where([data-state=open]),
.data-open\:animate-in:where([data-open]:not([data-open=false])) {
    animation-name: enter;
    animation-duration: var(--tw-duration, .15s);
    animation-timing-function: var(--tw-ease, ease);
}
.data-closed\:animate-out:where([data-state=closed]),
.data-closed\:animate-out:where([data-closed]:not([data-closed=false])) {
    animation-name: exit;
    animation-duration: var(--tw-duration, .15s);
    animation-timing-function: var(--tw-ease, ease);
    animation-fill-mode: forwards;
}
.data-open\:fade-in-0:where([data-state=open]),
.data-open\:fade-in-0:where([data-open]:not([data-open=false])) {
    --tw-enter-opacity: 0;
}
.data-closed\:fade-out-0:where([data-state=closed]),
.data-closed\:fade-out-0:where([data-closed]:not([data-closed=false])) {
    --tw-exit-opacity: 0;
}
.data-\[side\=right\]\:data-open\:slide-in-from-right-10[data-side=right]:where([data-state=open]),
.data-\[side\=right\]\:data-open\:slide-in-from-right-10[data-side=right]:where([data-open]:not([data-open=false])) {
    --tw-enter-translate-x: 2.5rem;
}
.data-\[side\=right\]\:data-closed\:slide-out-to-right-10[data-side=right]:where([data-state=closed]),
.data-\[side\=right\]\:data-closed\:slide-out-to-right-10[data-side=right]:where([data-closed]:not([data-closed=false])) {
    --tw-exit-translate-x: 2.5rem;
}
"#;

#[component]
fn NativeSheetOutTransitionApp() -> Element {
    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {COMPILED_NOVA_PARITY_CSS} }
        div { class: "style-nova", style: "padding: 32px;",
            Sheet {
                SheetTrigger {
                    id: "r3-sheet-trigger",
                    "Open Sheet"
                }
                SheetContent {
                    id: "r3-sheet-content",
                    side: SheetSide::Right,
                    SheetHeader {
                        SheetTitle { "Edit profile" }
                        SheetDescription { "Make changes to your profile." }
                    }
                    SheetClose {
                        id: "r3-sheet-close",
                        "Close Sheet"
                    }
                }
            }
            Sheet {
                SheetTrigger {
                    id: "r3-sheet-notrans-trigger",
                    "Open No-Transition Sheet"
                }
                SheetContent {
                    id: "r3-sheet-notrans-content",
                    side: SheetSide::Right,
                    style: "transition: none;",
                    SheetHeader {
                        SheetTitle { "Control" }
                        SheetDescription { "Control without transition." }
                    }
                    SheetClose {
                        id: "r3-sheet-notrans-close",
                        "Close Control"
                    }
                }
            }
        }
    }
}

#[test]
fn blitz_native_sheet_out_transition_live_frames() {
    let mut harness = mount_native(NativeSheetOutTransitionApp);
    advance_frame(&mut harness, 0.016);

    // Case A: Production `.cn-sheet-content` (has `transition duration-200 ease-in-out`).
    click_selector(&mut harness, "#r3-sheet-trigger");
    for step in 0..=6 {
        advance_frame(&mut harness, if step == 0 { 0.001 } else { 0.05 });
    }
    click_selector(&mut harness, "#r3-sheet-close");
    let mut case_a_exit = Vec::new();
    for step in 0..=6 {
        advance_frame(&mut harness, if step == 0 { 0.001 } else { 0.04 });
        let doc = harness.doc.inner();
        if let Some(nid) = doc.query_selector("#r3-sheet-content").ok().flatten() {
            let node = doc.get_node(nid).unwrap();
            let styles = node.primary_styles();
            let opacity = styles.as_ref().map(|s| s.get_effects().opacity);
            let transform = styles.as_ref().map(|s| format!("{:?}", s.get_box().transform));
            case_a_exit.push((step, doc.has_active_animations(nid), opacity, transform));
        } else {
            case_a_exit.push((step, false, None, None));
        }
    }
    eprintln!("=== CASE A (default .cn-sheet-content with transition) ===");
    for s in &case_a_exit {
        eprintln!("  step={}: anim={} opacity={:?} transform={:?}", s.0, s.1, s.2, s.3);
    }
    assert!(
        harness
            .doc
            .inner()
            .query_selector("#r3-sheet-content")
            .unwrap()
            .is_none(),
        "SheetContent (Case A) must unmount after exit finishes"
    );

    // Case B: Identical SheetContent with `transition: none;` control proving Stylo
    // `CascadeOrigin::Transitions > CascadeOrigin::Animations` shadowing is the sole cause.
    click_selector(&mut harness, "#r3-sheet-notrans-trigger");
    for step in 0..=6 {
        advance_frame(&mut harness, if step == 0 { 0.001 } else { 0.05 });
    }
    let settled_notrans_anim = {
        let doc = harness.doc.inner();
        let nid = doc.query_selector("#r3-sheet-notrans-content").unwrap().expect("control open");
        doc.has_active_animations(nid)
    };
    assert!(
        !settled_notrans_anim,
        "Control SheetContent without transition must settle with has_active_animations=false"
    );

    click_selector(&mut harness, "#r3-sheet-notrans-close");
    let mut case_b_exit = Vec::new();
    let mut saw_mid_exit_slide_and_fade = false;
    for step in 0..=6 {
        advance_frame(&mut harness, if step == 0 { 0.001 } else { 0.04 });
        let doc = harness.doc.inner();
        if let Some(nid) = doc.query_selector("#r3-sheet-notrans-content").ok().flatten() {
            let node = doc.get_node(nid).unwrap();
            let styles = node.primary_styles();
            let opacity = styles.as_ref().map(|s| s.get_effects().opacity);
            let transform = styles.as_ref().map(|s| format!("{:?}", s.get_box().transform));
            if let (Some(op), Some(tf)) = (opacity, transform.as_deref())
                && op > 0.05
                && op < 0.95
                && tf.contains("Translate3D(Length(")
                && !tf.contains("e-")
            {
                saw_mid_exit_slide_and_fade = true;
            }
            case_b_exit.push((step, doc.has_active_animations(nid), opacity, transform));
        } else {
            case_b_exit.push((step, false, None, None));
        }
    }
    eprintln!("=== CASE B (control SheetContent with transition: none) ===");
    for s in &case_b_exit {
        eprintln!("  step={}: anim={} opacity={:?} transform={:?}", s.0, s.1, s.2, s.3);
    }
    assert!(
        saw_mid_exit_slide_and_fade,
        "Control SheetContent (transition: none) must interpolate opacity and Translate3D(0..40px) during @keyframes exit"
    );
    assert!(
        harness
            .doc
            .inner()
            .query_selector("#r3-sheet-notrans-content")
            .unwrap()
            .is_none(),
        "Control SheetContent must unmount after exit finishes"
    );
}

#![allow(non_snake_case)]
use dioxus::prelude::*;
use shadcn_dioxus::checkbox::CheckedState;
use shadcn_dioxus::icons;
use shadcn_dioxus::sonner::{Toaster, toast as sonner_toast};
use shadcn_dioxus::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger, Alert, AlertAction,
    AlertDescription, AlertTitle, Badge, BarChart, Button, ButtonDirection, ButtonGroup,
    ButtonVariant, Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader,
    CardTitle, Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious,
    ChartConfig, ChartContainer, ChartDatum, ChartLegend, ChartLegendContent, Checkbox, DataTable,
    DataTableAlign, DataTableColumn, DateField, DateFieldInput, DateFieldLabel, Drawer,
    DrawerClose, DrawerContent, DrawerDescription, DrawerDirection, DrawerFooter, DrawerHeader,
    DrawerSnapPoint, DrawerTitle, DrawerTrigger, DropdownMenu, DropdownMenuContent,
    DropdownMenuItem, DropdownMenuTrigger, Empty, EmptyDescription, EmptyHeader, EmptyTitle, Field,
    FieldContent, FieldDescription, FieldLabel, FieldOrientation, InputGroup, InputGroupAddon,
    InputGroupText, InputGroupTextarea, Item, ItemContent, ItemDescription, ItemTitle, ItemVariant,
    MessageScroller, MessageScrollerButton, MessageScrollerContent, MessageScrollerItem,
    MessageScrollerProvider, MessageScrollerViewport, Meter, NavigationMenu, NavigationMenuContent,
    NavigationMenuItem, NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger, Progress,
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDefinition,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireItem, QuestionnaireItemDefinition,
    QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress, QuestionnaireShortcutMode,
    QuestionnaireSubmit, QuestionnaireSubmitData, QuestionnaireTitle, RadioGroup, RadioGroupItem,
    RatingGroup, ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup,
    RowIdFn, SHADCN_BASE_CSS, Switch, Tabs, TabsContent, TabsList, TabsTrigger, TimeField,
    TimeFieldInput, TimeFieldLabel, Toolbar, ToolbarButton,
};

#[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#[component]
fn NativeHostedApp() -> Element {
    oxidase::launch::ensure_document_context();

    let window = dioxus_native::use_window();
    use_hook(|| {
        let w = window.clone();
        std::rc::Rc::new(oxidase::launch::bind_host_redraw_requester(move || {
            w.request_redraw();
        }))
    });

    dioxus_native::use_window_event(move |event, _target| match event {
        dioxus_native::winit::event::WindowEvent::RedrawRequested => {
            oxidase::launch::step_hosted_frame();
        }
        dioxus_native::winit::event::WindowEvent::Occluded(occluded) => {
            oxidase::dom::document().set_document_hidden(*occluded);
        }
        dioxus_native::winit::event::WindowEvent::Focused(false) => {
            oxidase::dom::document().dispatch_window_blur();
        }
        _ => {}
    });

    rsx! {
        oxidase::launch::HostedRootWrapper {
            RootApp {}
        }
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
fn main() {
    let mut window_attributes = dioxus_native::WindowAttributes::default();
    let hidden = std::env::var("BLITZ_HOST_HIDDEN").as_deref() == Ok("1")
        || std::env::var("BLITZ_HEADLESS").as_deref() == Ok("1");
    if hidden {
        window_attributes = window_attributes.with_visible(false).with_active(false);
    } else if std::env::var("BLITZ_HOST_NO_ACTIVATE").as_deref() == Ok("1") {
        window_attributes = window_attributes.with_active(false);
    }

    let config = dioxus_native::Config::default().with_window_attributes(window_attributes);

    dioxus_native::launch_cfg(NativeHostedApp, vec![], vec![Box::new(config)]);
}

#[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
fn main() {
    dioxus::launch(RootApp);
}

#[component]
fn RootApp() -> Element {
    rsx! { App {} }
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/tailwind.css") }
        style { {include_str!("../../assets/pretendard.css")} }
        style { {SHADCN_BASE_CSS} }
        div {
            font_family: "var(--font-sans), 'Pretendard', sans-serif;",
            style: "min-height: 100vh; background-color: #f8fafc; padding: 2rem; display: flex; flex-direction: column; gap: 1.5rem; align-items: flex-start; font-family: var(--font-sans), 'Pretendard', sans-serif;",
            h1 {
                style: "font-size: 1.5rem; font-weight: 700; color: #0f172a;",
                "shadcn-dioxus Playground"
            }
            p {
                style: "font-size: 0.875rem; color: #64748b;",
                "Dual-host Web & Blitz Native runtime verification surface."
            }
            div {
                style: "display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center;",
                Button {
                    gui_test_id: "button-primary".to_string(),
                    "Primary Button"
                }
                Button {
                    id: "ac4-toast-trigger",
                    variant: ButtonVariant::Outline,
                    on_press: move |_| {
                        sonner_toast::success("Wave B3 live toast", None);
                    },
                    "Show Toast"
                }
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
                                style: "padding: 1rem; width: 280px;",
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
            WaveB5Section {}
            WaveEParitySection {}
            Toaster {
                rich_colors: true,
                close_button: true,
            }
        }
    }
}

#[component]
fn WaveB5Section() -> Element {
    let mut carousel_index = use_signal(|| 0usize);
    let mut scroller_messages = use_signal(|| {
        vec![
            "Message 1: Initialized session.".to_string(),
            "Message 2: Connected to runtime.".to_string(),
            "Message 3: Ready for streaming.".to_string(),
        ]
    });
    let mut q_submitted = use_signal(|| Option::<String>::None);

    let q_items = vec![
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
        section {
            id: "wave-b5-section",
            style: "width: 100%; max-width: 960px; display: flex; flex-direction: column; gap: 1.5rem; padding-top: 1.5rem; border-top: 1px solid #e2e8f0;",
            h2 {
                style: "font-size: 1.25rem; font-weight: 700; color: #0f172a;",
                "Wave B5 Interactive Verification"
            }

            // 1. Drawer
            div {
                style: "background: #ffffff; border: 1px solid #e2e8f0; border-radius: 0.5rem; padding: 1rem; display: flex; flex-direction: column; gap: 0.75rem;",
                h3 { style: "font-size: 1rem; font-weight: 600; color: #0f172a;", "1. Drawer" }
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
                        class: "inline-flex items-center justify-center rounded-md border px-3 py-2 text-sm font-medium",
                        "Open Drawer"
                    }
                    DrawerContent {
                        id: "b5-drawer-content",
                        DrawerHeader {
                            DrawerTitle { "Move Goal" }
                            DrawerDescription { "Adjust your daily activity target with snap points (0.4, 0.85)." }
                        }
                        div {
                            style: "padding: 1rem; text-align: center; color: #334155;",
                            "Interactive Wave B5 Drawer Body"
                        }
                        DrawerFooter {
                            DrawerClose {
                                id: "b5-drawer-close",
                                class: "inline-flex items-center justify-center rounded-md border px-3 py-2 text-sm font-medium",
                                "Close Drawer"
                            }
                        }
                    }
                }
            }

            // 2. Resizable
            div {
                style: "background: #ffffff; border: 1px solid #e2e8f0; border-radius: 0.5rem; padding: 1rem; display: flex; flex-direction: column; gap: 0.75rem;",
                h3 { style: "font-size: 1rem; font-weight: 600; color: #0f172a;", "2. Resizable" }
                div {
                    style: "width: 100%; height: 180px; border: 1px solid #cbd5e1; border-radius: 0.375rem; overflow: hidden;",
                    ResizablePanelGroup {
                        id: "b5-resizable-group",
                        orientation: ResizableOrientation::Horizontal,
                        default_layout: Some(vec![40.0, 60.0]),
                        ResizablePanel {
                            id: "b5-resizable-panel-1",
                            default_size: Some(40.0),
                            min_size: 20.0,
                            div {
                                style: "padding: 1rem; height: 100%; background: #f8fafc;",
                                "Panel 1 (40%)"
                            }
                        }
                        ResizableHandle {
                            id: "b5-resizable-handle",
                            with_handle: true,
                        }
                        ResizablePanel {
                            id: "b5-resizable-panel-2",
                            default_size: Some(60.0),
                            min_size: 20.0,
                            div {
                                style: "padding: 1rem; height: 100%; background: #ffffff;",
                                "Panel 2 (60%)"
                            }
                        }
                    }
                }
            }

            // 3. Carousel
            div {
                style: "background: #ffffff; border: 1px solid #e2e8f0; border-radius: 0.5rem; padding: 1rem; display: flex; flex-direction: column; gap: 0.75rem;",
                h3 { style: "font-size: 1rem; font-weight: 600; color: #0f172a;", "3. Carousel" }
                div {
                    id: "b5-carousel-status",
                    "data-index": "{carousel_index}",
                    style: "font-size: 0.875rem; color: #475569;",
                    "Active Slide: {carousel_index() + 1} / 3"
                }
                div {
                    style: "padding: 0 3.5rem; width: 100%; max-width: 440px;",
                    Carousel {
                        id: "b5-carousel",
                        on_select: move |idx| carousel_index.set(idx),
                        CarouselContent {
                            id: "b5-carousel-content",
                            CarouselItem {
                                index: Some(0),
                                div {
                                    style: "padding: 2rem; border: 1px solid #e2e8f0; border-radius: 0.375rem; text-align: center; background: #f8fafc;",
                                    "Slide 1"
                                }
                            }
                            CarouselItem {
                                index: Some(1),
                                div {
                                    style: "padding: 2rem; border: 1px solid #e2e8f0; border-radius: 0.375rem; text-align: center; background: #f8fafc;",
                                    "Slide 2"
                                }
                            }
                            CarouselItem {
                                index: Some(2),
                                div {
                                    style: "padding: 2rem; border: 1px solid #e2e8f0; border-radius: 0.375rem; text-align: center; background: #f8fafc;",
                                    "Slide 3"
                                }
                            }
                        }
                        CarouselPrevious { id: "b5-carousel-prev" }
                        CarouselNext { id: "b5-carousel-next" }
                    }
                }
            }

            // 4. MessageScroller
            div {
                style: "background: #ffffff; border: 1px solid #e2e8f0; border-radius: 0.5rem; padding: 1rem; display: flex; flex-direction: column; gap: 0.75rem;",
                h3 { style: "font-size: 1rem; font-weight: 600; color: #0f172a;", "4. MessageScroller" }
                MessageScrollerProvider {
                    div {
                        style: "display: flex; gap: 0.5rem;",
                        Button {
                            id: "b5-scroller-append",
                            variant: ButtonVariant::Outline,
                            on_press: move |_| {
                                let next_num = scroller_messages.read().len() + 1;
                                scroller_messages
                                    .write()
                                    .push(format!("Message {next_num}: Appended entry."));
                            },
                            "Append Message"
                        }
                    }
                    div {
                        style: "height: 180px; border: 1px solid #cbd5e1; border-radius: 0.375rem; position: relative;",
                        MessageScroller {
                            id: "b5-scroller",
                            auto_scroll: true,
                            MessageScrollerViewport {
                                id: "b5-scroller-viewport",
                                MessageScrollerContent {
                                    id: "b5-scroller-content",
                                    for (idx, text) in scroller_messages.read().iter().enumerate() {
                                        MessageScrollerItem {
                                            key: "b5-msg-{idx}",
                                            message_id: "msg-{idx}",
                                            div {
                                                style: "padding: 0.5rem 0.75rem; border-bottom: 1px solid #f1f5f9; font-size: 0.875rem;",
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

            // 5. Questionnaire
            div {
                style: "background: #ffffff; border: 1px solid #e2e8f0; border-radius: 0.5rem; padding: 1rem; display: flex; flex-direction: column; gap: 0.75rem;",
                h3 { style: "font-size: 1rem; font-weight: 600; color: #0f172a;", "5. Questionnaire" }
                Questionnaire {
                    id: "b5-questionnaire",
                    items: Some(q_items),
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
                        q_submitted.set(Some(format!("framework={framework}, target={target}")));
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
                    "data-submitted": if q_submitted.read().is_some() { "true" } else { "false" },
                    "data-answer": q_submitted.read().clone().unwrap_or_default(),
                    style: "font-size: 0.875rem; color: #334155;",
                    if let Some(answer) = q_submitted.read().as_ref() {
                        "Submitted: {answer}"
                    } else {
                        "Pending submission"
                    }
                }
            }
        }
    }
}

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

const WAVE_E_PARITY_LAYOUT_CSS: &str = r#"
#wave-e-parity-section [data-slot="chart"] {
  position: relative;
  width: 100%;
  min-height: 200px;
  display: flex;
  flex-direction: column;
}
#wave-e-parity-section [data-slot="chart-bar"] {
  position: relative;
  width: 100%;
  height: 160px;
}
#wave-e-parity-section [data-slot="chart"] svg {
  display: block;
  width: 100%;
  height: 100%;
}
"#;

#[component]
fn WaveEParitySection() -> Element {
    let mut dark = use_signal(|| false);

    let chart_config = ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let chart_data = vec![
        ChartDatum::new("Jan")
            .with_value("desktop", 186.0)
            .with_value("mobile", 80.0),
        ChartDatum::new("Feb")
            .with_value("desktop", 305.0)
            .with_value("mobile", 200.0),
        ChartDatum::new("Mar")
            .with_value("desktop", 237.0)
            .with_value("mobile", 120.0),
    ];

    let parity_rows = vec![
        ParityRow {
            id: "row-1",
            name: "Web Chromium",
            status: "Active",
        },
        ParityRow {
            id: "row-2",
            name: "Blitz Native",
            status: "Active",
        },
    ];

    let parity_columns = vec![
        DataTableColumn::new("name", "Host", parity_row_name),
        DataTableColumn::new("status", "Status", parity_row_status)
            .with_align(DataTableAlign::Right),
    ];

    let card_style = "background-color: var(--card); color: var(--card-foreground); border: 1px solid var(--border); border-radius: 0.375rem; padding: 0.75rem; min-height: 48px; display: flex; flex-direction: column; gap: 0.5rem;";

    rsx! {
        style { {WAVE_E_PARITY_LAYOUT_CSS} }
        section {
            id: "wave-e-parity-section",
            class: if dark() { "dark" } else { "" },
            "data-theme": if dark() { "dark" } else { "light" },
            style: "width: 100%; max-width: 960px; background-color: var(--background); color: var(--foreground); padding: 1rem; border: 1px solid var(--border); border-radius: 0.5rem; display: flex; flex-direction: column; gap: 1rem;",
            h2 {
                style: "font-size: 1.25rem; font-weight: 700;",
                "Wave E Cross-Host Parity Matrix"
            }

            // Interactive parity controls
            div {
                style: "display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center;",
                Button {
                    id: "parity-dark-toggle",
                    gui_test_id: "parity-dark-toggle",
                    variant: ButtonVariant::Outline,
                    on_press: move |_| {
                        let next = !dark();
                        dark.set(next);
                        #[cfg(target_arch = "wasm32")]
                        {
                            let _ = document::eval(&format!(
                                "document.documentElement.classList.toggle('dark', {next});"
                            ));
                        }
                    },
                    if dark() { "Switch to Light" } else { "Switch to Dark" }
                }
                Button {
                    id: "parity-focus-btn",
                    gui_test_id: "parity-focus-btn",
                    variant: ButtonVariant::Default,
                    "Focus Target"
                }
                Button {
                    id: "parity-toast-btn",
                    gui_test_id: "parity-toast-btn",
                    variant: ButtonVariant::Secondary,
                    on_press: move |_| {
                        sonner_toast::success("Wave E parity toast", None);
                    },
                    "Parity Toast"
                }
                DropdownMenu {
                    DropdownMenuTrigger {
                        id: "parity-translucent-menu-trigger",
                        "data-gui-test-id": "parity-translucent-menu-trigger",
                        style: "padding: 0.375rem 0.75rem; border: 1px solid var(--border); border-radius: 0.375rem;",
                        "Translucent Menu"
                    }
                    DropdownMenuContent {
                        id: "parity-translucent-menu-content",
                        portal_disabled: true,
                        style: "padding: 0.5rem; min-width: 180px; border-radius: 0.375rem;",
                        DropdownMenuItem { "Profile" }
                        DropdownMenuItem { "Settings" }
                    }
                }
            }

            // Inline Lucide SVG icon strip
            div {
                "data-parity-icons": "true",
                style: "display: flex; gap: 0.5rem; align-items: center;",
                icons::ArrowDown { class: "size-4", style: "width: 16px; height: 16px;" }
                icons::Check { class: "size-4", style: "width: 16px; height: 16px;" }
                icons::ChevronDown { class: "size-4", style: "width: 16px; height: 16px;" }
                icons::ChevronLeft { class: "size-4", style: "width: 16px; height: 16px;" }
                icons::Star { class: "size-4", style: "width: 16px; height: 16px;" }
            }

            // 21-card :has()-affected & cross-wave parity grid
            div {
                style: "display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 0.75rem; width: 100%;",

                div {
                    "data-parity-card": "card",
                    "data-gui-test-id": "parity-card",
                    style: "{card_style}",
                    Card {
                        has_footer: true,
                        CardHeader {
                            has_action: true,
                            has_description: true,
                            CardTitle { "Parity Card" }
                            CardDescription { "Card description" }
                            CardAction {
                                Badge { "New" }
                            }
                        }
                        CardContent { "Card body content" }
                        CardFooter { "Card footer" }
                    }
                }

                div {
                    "data-parity-card": "input-group",
                    "data-gui-test-id": "parity-input-group",
                    style: "{card_style}",
                    InputGroup {
                        has_textarea: true,
                        InputGroupAddon {
                            InputGroupText { "@" }
                        }
                        InputGroupTextarea { rows: 2 }
                    }
                }

                div {
                    "data-parity-card": "field",
                    style: "{card_style}",
                    Field {
                        has_content: true,
                        orientation: FieldOrientation::Horizontal,
                        FieldLabel {
                            has_field: false,
                            "Username"
                        }
                        FieldContent {
                            FieldDescription { "Public handle" }
                        }
                    }
                }

                div {
                    "data-parity-card": "button-group",
                    style: "{card_style}",
                    ButtonGroup {
                        nested: true,
                        Button { variant: ButtonVariant::Outline, "Left" }
                        Button { variant: ButtonVariant::Outline, "Right" }
                    }
                }

                div {
                    "data-parity-card": "item",
                    style: "{card_style}",
                    Item {
                        variant: ItemVariant::Outline,
                        ItemContent {
                            ItemTitle { "Parity Item" }
                            ItemDescription { "Supporting item description" }
                        }
                    }
                }

                div {
                    "data-parity-card": "empty",
                    style: "{card_style}",
                    Empty {
                        EmptyHeader {
                            EmptyTitle { "No records" }
                            EmptyDescription { "Create an entry to begin." }
                        }
                    }
                }

                div {
                    "data-parity-card": "alert",
                    "data-gui-test-id": "parity-alert",
                    style: "{card_style}",
                    Alert {
                        has_icon: true,
                        has_action: true,
                        icons::Check { class: "size-4", style: "width: 16px; height: 16px;" }
                        AlertTitle { "Parity Alert" }
                        AlertDescription { "Explicit icon and action layout." }
                        AlertAction {
                            Badge { "OK" }
                        }
                    }
                }

                div {
                    "data-parity-card": "badge",
                    style: "{card_style}",
                    Badge {
                        icon_start: true,
                        icons::Star { class: "size-3", style: "width: 12px; height: 12px;" }
                        "Verified"
                    }
                }

                div {
                    "data-parity-card": "checkbox",
                    style: "{card_style}",
                    div {
                        style: "display: flex; align-items: center; gap: 0.5rem;",
                        Checkbox {
                            default_checked: CheckedState::Checked,
                            style: "width: 18px; height: 18px; border: 1px solid var(--border); display: inline-flex; align-items: center; justify-content: center;",
                        }
                        span { "Accept terms" }
                    }
                }

                div {
                    "data-parity-card": "switch",
                    style: "{card_style}",
                    div {
                        style: "display: flex; align-items: center; gap: 0.5rem;",
                        Switch {
                            default_checked: true,
                            style: "width: 36px; height: 20px; border: 1px solid var(--border); border-radius: 9999px; display: inline-flex; align-items: center;",
                        }
                        span { "Notifications" }
                    }
                }

                div {
                    "data-parity-card": "radio-group",
                    style: "{card_style}",
                    RadioGroup {
                        default_value: "a",
                        style: "display: flex; gap: 0.75rem; align-items: center;",
                        RadioGroupItem {
                            value: "a",
                            style: "width: 16px; height: 16px; border: 1px solid var(--border); border-radius: 9999px;",
                        }
                        RadioGroupItem {
                            value: "b",
                            style: "width: 16px; height: 16px; border: 1px solid var(--border); border-radius: 9999px;",
                        }
                    }
                }

                div {
                    "data-parity-card": "tabs",
                    style: "{card_style}",
                    Tabs {
                        default_value: "tab1",
                        TabsList {
                            TabsTrigger { value: "tab1", "Overview" }
                            TabsTrigger { value: "tab2", "Details" }
                        }
                        TabsContent { value: "tab1", "Overview panel" }
                        TabsContent { value: "tab2", "Details panel" }
                    }
                }

                div {
                    "data-parity-card": "accordion",
                    style: "{card_style}",
                    Accordion {
                        default_value: "item-1",
                        AccordionItem {
                            value: "item-1",
                            AccordionTrigger { "Dual-host parity?" }
                            AccordionContent { "Verified on Web and Blitz Native." }
                        }
                    }
                }

                div {
                    "data-parity-card": "progress",
                    style: "{card_style}",
                    Progress {
                        value: Some(66.0),
                        style: "height: 8px; width: 100%; background-color: var(--secondary); border-radius: 9999px;",
                    }
                }

                div {
                    "data-parity-card": "meter",
                    "data-gui-test-id": "parity-meter",
                    style: "{card_style}",
                    Meter {
                        value: 72.0,
                        min: 0.0,
                        max: 100.0,
                        style: "height: 8px; width: 100%; background-color: var(--secondary); border-radius: 9999px;",
                    }
                }

                div {
                    "data-parity-card": "toolbar",
                    "data-gui-test-id": "parity-toolbar",
                    style: "{card_style}",
                    Toolbar {
                        ToolbarButton { "Bold" }
                        ToolbarButton { "Italic" }
                    }
                }

                div {
                    "data-parity-card": "rating-group",
                    "data-gui-test-id": "parity-rating-group",
                    style: "{card_style}",
                    RatingGroup {
                        default_value: Some(4.0),
                        max: 5,
                    }
                }

                div {
                    "data-parity-card": "date-field",
                    style: "{card_style}",
                    DateField {
                        DateFieldLabel { "Date" }
                        DateFieldInput {}
                    }
                }

                div {
                    "data-parity-card": "time-field",
                    style: "{card_style}",
                    TimeField {
                        TimeFieldLabel { "Time" }
                        TimeFieldInput {}
                    }
                }

                div {
                    "data-parity-card": "chart",
                    "data-gui-test-id": "parity-chart",
                    style: "{card_style}",
                    ChartContainer {
                        id: "parity-bar",
                        config: chart_config,
                        data: chart_data.clone(),
                        BarChart { data: chart_data }
                        ChartLegend {
                            ChartLegendContent {}
                        }
                    }
                }

                div {
                    "data-parity-card": "data-table",
                    "data-gui-test-id": "parity-data-table",
                    style: "{card_style}",
                    DataTable::<ParityRow> {
                        data: parity_rows,
                        columns: parity_columns,
                        row_id: RowIdFn(parity_row_id),
                        page_size: 2,
                        enable_row_selection: false,
                        enable_pagination: false,
                        enable_column_visibility: false,
                    }
                }
            }
        }
    }
}

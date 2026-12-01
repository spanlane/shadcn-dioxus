#![allow(non_snake_case)]
use dioxus::prelude::*;
use shadcn_dioxus::sonner::{Toaster, toast as sonner_toast};
use shadcn_dioxus::{
    Button, ButtonDirection, ButtonVariant, Carousel, CarouselContent, CarouselItem, CarouselNext,
    CarouselPrevious, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerDirection,
    DrawerFooter, DrawerHeader, DrawerSnapPoint, DrawerTitle, DrawerTrigger, MessageScroller,
    MessageScrollerButton, MessageScrollerContent, MessageScrollerItem, MessageScrollerProvider,
    MessageScrollerViewport, NavigationMenu, NavigationMenuContent, NavigationMenuItem,
    NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger, Questionnaire,
    QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDefinition, QuestionnaireChoices,
    QuestionnaireDescription, QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireNext,
    QuestionnairePrevious, QuestionnaireProgress, QuestionnaireShortcutMode, QuestionnaireSubmit,
    QuestionnaireSubmitData, QuestionnaireTitle, ResizableHandle, ResizableOrientation,
    ResizablePanel, ResizablePanelGroup, SHADCN_BASE_CSS,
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

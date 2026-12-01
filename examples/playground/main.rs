#![allow(non_snake_case)]
use dioxus::prelude::*;
use shadcn_dioxus::sonner::{Toaster, toast as sonner_toast};
use shadcn_dioxus::{
    Button, ButtonVariant, NavigationMenu, NavigationMenuContent, NavigationMenuItem,
    NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger, SHADCN_BASE_CSS,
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
            Toaster {
                rich_colors: true,
                close_button: true,
            }
        }
    }
}

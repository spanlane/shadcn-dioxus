use dioxus::prelude::*;
use monoxus::foundation::overlay::{PlacementAlign, PlacementSide};
use monoxus::popover::{
    PopoverContent, PopoverPortal, PopoverRoot, PopoverScrollLockPolicy, PopoverTrigger,
};
use shadcn_dioxus::{ButtonSize, ButtonVariant, button_variants, cn};

use crate::docs_data::nav_sections;
use crate::routes::Route;

const TOP_LEVEL_SECTIONS: &[(&str, &str)] = &[
    ("Introduction", "/docs/introduction"),
    ("Components", "/docs/components"),
    ("Installation", "/docs/installation"),
    ("Theming", "/docs/theming"),
    ("CLI", "/docs/cli"),
    ("Forms", "/docs/forms"),
    ("Registry", "/docs/registry"),
    ("Changelog", "/docs/changelog"),
];

/// Mobile navigation menu backed by `monoxus::popover` with non-modal independent scroll lock.
#[component]
pub fn MobileNav(
    mut open: Signal<bool>,
    #[props(default, into)] class: Option<String>,
) -> Element {
    let base_trigger_class = button_variants(
        ButtonVariant::Ghost,
        ButtonSize::Default,
        Some(
            "extend-touch-target h-8 touch-manipulation items-center justify-start gap-2.5 p-0! hover:bg-transparent focus-visible:bg-transparent focus-visible:ring-0 active:bg-transparent dark:hover:bg-transparent aria-expanded:bg-transparent data-[state=open]:bg-transparent active:translate-y-0! active:opacity-100!",
        ),
    );
    let trigger_class = cn([base_trigger_class.as_str(), class.as_deref().unwrap_or("")]);

    rsx! {
        PopoverRoot {
            open: Some(open()),
            on_open_change: move |next| open.set(next),
            PopoverTrigger {
                class: "{trigger_class}",
                "data-slot": "button",
                div {
                    class: "relative flex h-8 w-4 items-center justify-center",
                    div {
                        class: "relative size-4",
                        span {
                            class: if open() {
                                "absolute left-0 block h-0.5 w-4 bg-foreground transition-all duration-100 top-[0.4rem] -rotate-45"
                            } else {
                                "absolute left-0 block h-0.5 w-4 bg-foreground transition-all duration-100 top-1"
                            },
                        }
                        span {
                            class: if open() {
                                "absolute left-0 block h-0.5 w-4 bg-foreground transition-all duration-100 top-[0.4rem] rotate-45"
                            } else {
                                "absolute left-0 block h-0.5 w-4 bg-foreground transition-all duration-100 top-2.5"
                            },
                        }
                    }
                    span { class: "sr-only", "Toggle Menu" }
                }
                span {
                    class: "flex h-8 items-center text-lg leading-none font-medium",
                    "Menu"
                }
            }
            PopoverPortal {
                PopoverContent {
                    side: Some(PlacementSide::Bottom),
                    align: Some(PlacementAlign::Start),
                    align_offset: Some(-16.0),
                    side_offset: Some(14.0),
                    collision_padding: Some(0.0),
                    scroll_lock: Some(PopoverScrollLockPolicy::enabled()),
                    class: "no-scrollbar z-50 h-(--monoxus-popover-content-available-height) w-(--monoxus-popover-content-available-width) overflow-y-auto rounded-none border-none bg-background/90 p-0 shadow-none backdrop-blur duration-100 outline-hidden data-open:animate-none!",
                    div {
                        class: "flex flex-col gap-12 overflow-auto px-6 py-6",
                        // 1. Menu
                        div {
                            class: "flex flex-col gap-4",
                            div {
                                class: "text-sm font-medium text-muted-foreground",
                                "Menu"
                            }
                            div {
                                class: "flex flex-col gap-3",
                                Link {
                                    to: Route::Home {},
                                    onclick: move |_| open.set(false),
                                    class: "flex items-center gap-2 text-2xl font-medium",
                                    "Home"
                                }
                                Link {
                                    to: Route::DocPageView { slug: vec!["installation".to_string()] },
                                    onclick: move |_| open.set(false),
                                    class: "flex items-center gap-2 text-2xl font-medium",
                                    "Docs"
                                }
                                Link {
                                    to: Route::ComponentsIndex {},
                                    onclick: move |_| open.set(false),
                                    class: "flex items-center gap-2 text-2xl font-medium",
                                    "Components"
                                }
                                Link {
                                    to: Route::BlocksIndex {},
                                    onclick: move |_| open.set(false),
                                    class: "flex items-center gap-2 text-2xl font-medium",
                                    "Blocks"
                                }
                                Link {
                                    to: Route::ChartsCategory { chart_type: "area".to_string() },
                                    onclick: move |_| open.set(false),
                                    class: "flex items-center gap-2 text-2xl font-medium",
                                    "Charts"
                                }
                                Link {
                                    to: Route::ExamplePage { slug: "dashboard".to_string() },
                                    onclick: move |_| open.set(false),
                                    class: "flex items-center gap-2 text-2xl font-medium",
                                    "Examples"
                                }
                                Link {
                                    to: Route::Colors {},
                                    onclick: move |_| open.set(false),
                                    class: "flex items-center gap-2 text-2xl font-medium",
                                    "Colors"
                                }
                                Link {
                                    to: Route::Typeset {},
                                    onclick: move |_| open.set(false),
                                    class: "flex items-center gap-2 text-2xl font-medium",
                                    "Typeset"
                                }
                                Link {
                                    to: Route::Create {},
                                    onclick: move |_| open.set(false),
                                    class: "flex items-center gap-2 text-2xl font-medium",
                                    "Create"
                                }
                            }
                        }

                        // 2. Sections
                        div {
                            class: "flex flex-col gap-4",
                            div {
                                class: "text-sm font-medium text-muted-foreground",
                                "Sections"
                            }
                            div {
                                class: "flex flex-col gap-3",
                                for (label, path) in TOP_LEVEL_SECTIONS.iter().copied() {
                                    Link {
                                        key: "{path}",
                                        to: path,
                                        onclick: move |_| open.set(false),
                                        class: "flex items-center gap-2 text-2xl font-medium",
                                        "{label}"
                                    }
                                }
                            }
                        }

                        // 3. Doc groups
                        div {
                            class: "flex flex-col gap-8",
                            for section in nav_sections().iter() {
                                div {
                                    key: "{section.title}",
                                    class: "flex flex-col gap-4",
                                    div {
                                        class: "text-sm font-medium text-muted-foreground",
                                        "{section.title}"
                                    }
                                    div {
                                        class: "flex flex-col gap-3",
                                        for item in section.items.iter() {
                                            Link {
                                                key: "{item.path}",
                                                to: item.path,
                                                onclick: move |_| open.set(false),
                                                class: "flex items-center gap-2 text-2xl font-medium",
                                                "{item.title}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

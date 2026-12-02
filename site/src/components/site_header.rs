use dioxus::prelude::*;
use dioxus_icons::lucide::{Menu, Moon, Search, Sun, X};
use monoxus::button::Button;
use monoxus::dialog::{
    DialogClose, DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot,
    DialogTitle, DialogTrigger,
};
use monoxus::foundation::overlay::PlacementSide;
use monoxus::toggle::Toggle;
use monoxus::tooltip::{TooltipContent, TooltipPortal, TooltipRoot, TooltipTrigger};

use shadcn_dioxus_schema::themes::STYLE_METADATA;

use crate::components::icons::{GithubIcon, ShadcnDioxusMark};
use crate::components::search_dialog::SearchDialog;
use crate::components::sidebar_nav::SidebarNavList;
use crate::design_system::use_design_system;
use crate::docs_data::SHADCN_DIOXUS_VERSION;
use crate::routes::Route;
use crate::theme::use_theme;

/// Sticky site header shared by the landing page and documentation layout.
#[component]
pub fn SiteHeader() -> Element {
    let mut theme = use_theme();
    let mut ds = use_design_system();
    let is_dark = theme.is_dark();
    let active_style = ds.current().style;
    let mut search_open = use_signal(|| false);
    let mut mobile_open = use_signal(|| false);
    let version_tag = format!("v{SHADCN_DIOXUS_VERSION}");

    rsx! {
        header {
            class: "sticky top-0 z-40 h-[71px] w-full border-b border-border bg-background/85 backdrop-blur-md",
            div {
                class: "mx-auto flex h-full max-w-[1440px] items-center justify-between gap-4 px-4 sm:px-6 lg:px-8",

                // Left: Brand + Primary Navigation
                div {
                    class: "flex items-center gap-6",
                    div {
                        class: "flex items-center gap-2.5",
                        Link {
                            to: Route::Home {},
                            class: "inline-flex items-center gap-2.5 rounded-md text-foreground transition-opacity hover:opacity-85 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            ShadcnDioxusMark { class: "h-6 w-6" }
                            span {
                                class: "text-[15px] font-semibold tracking-tight",
                                "shadcn-dioxus"
                            }
                        }
                        TooltipRoot {
                            TooltipTrigger {
                                class: "inline-flex items-center rounded-full border border-border bg-muted/80 px-2 py-0.5 font-mono text-[11px] font-medium text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                "{version_tag}"
                            }
                            TooltipPortal {
                                TooltipContent {
                                    side: PlacementSide::Bottom,
                                    side_offset: 8.0,
                                    class: "relative z-50 rounded-md border border-border bg-popover px-2.5 py-1.5 text-xs font-medium text-popover-foreground shadow-md",
                                    "Dioxus 0.8 · Tailwind v4 · Monoxus"
                                }
                            }
                        }
                    }

                    nav {
                        aria_label: "Primary",
                        class: "hidden items-center gap-5 text-sm font-medium md:flex",
                        Link {
                            to: Route::DocPageView { slug: vec!["installation".to_string()] },
                            class: "rounded-sm text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Docs"
                        }
                        Link {
                            to: Route::ComponentsIndex {},
                            class: "rounded-sm text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Components"
                        }
                        Link {
                            to: Route::BlocksIndex {},
                            class: "rounded-sm text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Blocks"
                        }
                        Link {
                            to: Route::ChartsIndex {},
                            class: "rounded-sm text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Charts"
                        }
                        Link {
                            to: Route::ExamplesIndex {},
                            class: "rounded-sm text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Examples"
                        }
                        Link {
                            to: Route::Colors {},
                            class: "rounded-sm text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Colors"
                        }
                        Link {
                            to: Route::Create {},
                            class: "rounded-sm text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Create"
                        }
                    }
                }

                // Right: Style Switcher, Search, Theme Toggle, GitHub, Mobile Drawer
                div {
                    class: "flex items-center gap-2",
                    label {
                        class: "hidden items-center md:inline-flex",
                        span { class: "sr-only", "Visual style" }
                        select {
                            aria_label: "Visual style",
                            title: "Switch visual style",
                            value: "{active_style}",
                            onchange: move |evt| {
                                let next_style = evt.value();
                                ds.update(|cfg| cfg.style = next_style);
                                let updated = ds.current();
                                ds.sync_url(&updated);
                            },
                            class: "h-9 rounded-md border border-input bg-card px-2.5 text-xs font-medium text-foreground shadow-xs transition-colors hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            for style_meta in STYLE_METADATA.iter() {
                                option {
                                    key: "{style_meta.name}",
                                    value: "{style_meta.name}",
                                    selected: style_meta.name == active_style.as_str(),
                                    "{style_meta.label}"
                                }
                            }
                        }
                    }
                    Button {
                        class: "hidden h-9 items-center gap-2.5 rounded-md border border-input bg-card px-3 text-xs font-medium text-muted-foreground shadow-xs transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background sm:inline-flex",
                        aria_label: "Search documentation",
                        on_click: move |_| search_open.set(true),
                        Search {
                            class: "h-3.5 w-3.5 text-muted-foreground",
                            "aria-hidden": "true",
                        }
                        span { "Search docs..." }
                        kbd {
                            class: "ml-2 rounded border border-input bg-muted/70 px-1.5 py-0.5 font-mono text-[10px] font-medium text-muted-foreground",
                            "⌘K"
                        }
                    }

                    Button {
                        class: "inline-flex h-9 w-9 items-center justify-center rounded-md border border-input bg-card text-muted-foreground shadow-xs transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background sm:hidden",
                        aria_label: "Search documentation",
                        on_click: move |_| search_open.set(true),
                        Search { class: "h-4 w-4", "aria-hidden": "true" }
                    }

                    Toggle {
                        pressed: Some(is_dark),
                        on_pressed_change: move |_| theme.toggle(),
                        aria_label: if is_dark { "Switch to light mode" } else { "Switch to dark mode" },
                        title: if is_dark { "Switch to light mode" } else { "Switch to dark mode" },
                        class: "inline-flex h-9 w-9 items-center justify-center rounded-md border border-input bg-card text-muted-foreground shadow-xs transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                        Sun { class: "hidden h-4 w-4 dark:block", "aria-hidden": "true" }
                        Moon { class: "h-4 w-4 dark:hidden", "aria-hidden": "true" }
                    }

                    Button {
                        href: "https://github.com/techton7/shadcn-dioxus",
                        target: "_blank",
                        rel: "noreferrer",
                        aria_label: "shadcn-dioxus on GitHub",
                        class: "inline-flex h-9 w-9 items-center justify-center rounded-md border border-input bg-card text-muted-foreground shadow-xs transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                        GithubIcon { class: "h-4 w-4" }
                    }

                    // Mobile navigation drawer
                    div {
                        class: "lg:hidden",
                        DialogRoot {
                            open: Some(mobile_open()),
                            on_open_change: move |next| mobile_open.set(next),
                            DialogTrigger {
                                class: "inline-flex h-9 w-9 items-center justify-center rounded-md border border-input bg-card text-muted-foreground shadow-xs transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                span { class: "sr-only", "Open navigation menu" }
                                Menu { class: "h-4 w-4", "aria-hidden": "true" }
                            }
                            DialogPortal {
                                DialogOverlay {
                                    class: "fixed inset-0 z-50 bg-black/50 backdrop-blur-[2px]",
                                }
                                DialogContent {
                                    class: "fixed inset-y-0 left-0 z-50 flex w-[min(85vw,20rem)] flex-col border-r border-border bg-background p-5 shadow-lg outline-hidden",
                                    div {
                                        class: "mb-5 flex items-center justify-between border-b border-border pb-4 pr-10",
                                        DialogTitle {
                                            class: "flex items-center gap-2 text-sm font-semibold text-foreground",
                                            ShadcnDioxusMark { class: "h-5 w-5" }
                                            "shadcn-dioxus"
                                        }
                                        DialogDescription {
                                            class: "sr-only",
                                            "Navigate shadcn-dioxus documentation sections and components."
                                        }
                                    }

                                    div {
                                        class: "mb-4 flex flex-wrap gap-2 border-b border-border pb-4 text-xs font-medium",
                                        Link {
                                            to: Route::DocPageView { slug: vec!["installation".to_string()] },
                                            onclick: move |_| mobile_open.set(false),
                                            class: "rounded-md border border-border px-2.5 py-1.5 text-foreground hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            "Docs"
                                        }
                                        Link {
                                            to: Route::ComponentsIndex {},
                                            onclick: move |_| mobile_open.set(false),
                                            class: "rounded-md border border-border px-2.5 py-1.5 text-foreground hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            "Components"
                                        }
                                        Link {
                                            to: Route::BlocksIndex {},
                                            onclick: move |_| mobile_open.set(false),
                                            class: "rounded-md border border-border px-2.5 py-1.5 text-foreground hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            "Blocks"
                                        }
                                        Link {
                                            to: Route::ChartsIndex {},
                                            onclick: move |_| mobile_open.set(false),
                                            class: "rounded-md border border-border px-2.5 py-1.5 text-foreground hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            "Charts"
                                        }
                                        Link {
                                            to: Route::ExamplesIndex {},
                                            onclick: move |_| mobile_open.set(false),
                                            class: "rounded-md border border-border px-2.5 py-1.5 text-foreground hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            "Examples"
                                        }
                                        Link {
                                            to: Route::Colors {},
                                            onclick: move |_| mobile_open.set(false),
                                            class: "rounded-md border border-border px-2.5 py-1.5 text-foreground hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            "Colors"
                                        }
                                        Link {
                                            to: Route::Create {},
                                            onclick: move |_| mobile_open.set(false),
                                            class: "rounded-md border border-border px-2.5 py-1.5 text-foreground hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            "Create"
                                        }
                                        Link {
                                            to: Route::Typeset {},
                                            onclick: move |_| mobile_open.set(false),
                                            class: "rounded-md border border-border px-2.5 py-1.5 text-foreground hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            "Typeset"
                                        }
                                    }

                                    div {
                                        class: "mb-4 flex items-center justify-between gap-2 border-b border-border pb-4 text-xs",
                                        span {
                                            class: "font-medium text-muted-foreground",
                                            "Style"
                                        }
                                        select {
                                            aria_label: "Visual style",
                                            value: "{active_style}",
                                            onchange: move |evt| {
                                                let next_style = evt.value();
                                                ds.update(|cfg| cfg.style = next_style);
                                                let updated = ds.current();
                                                ds.sync_url(&updated);
                                            },
                                            class: "h-8 rounded-md border border-input bg-card px-2 text-xs font-medium text-foreground shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            for style_meta in STYLE_METADATA.iter() {
                                                option {
                                                    key: "{style_meta.name}",
                                                    value: "{style_meta.name}",
                                                    selected: style_meta.name == active_style.as_str(),
                                                    "{style_meta.label}"
                                                }
                                            }
                                        }
                                    }

                                    div {
                                        class: "min-h-0 flex-1 overflow-y-auto overscroll-contain px-1",
                                        SidebarNavList {
                                            on_navigate: move |_| mobile_open.set(false),
                                        }
                                    }

                                    DialogClose {
                                        class: "absolute top-4 right-4 inline-flex h-8 w-8 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                        span { class: "sr-only", "Close" }
                                        X { class: "h-4 w-4", "aria-hidden": "true" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        SearchDialog { open: search_open }
    }
}

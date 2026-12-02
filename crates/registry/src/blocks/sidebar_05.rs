#![forbid(unsafe_code)]

//! `sidebar-05`: Application shell with collapsible submenu groups using
//! `+`/`-` indicators and a search input in `SidebarHeader`.

use dioxus::prelude::*;

use crate::icons::{Minus, Search};
use crate::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};
use crate::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::ui::separator::{Separator, SeparatorOrientation};
use crate::ui::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarHeader, SidebarInput, SidebarInset, SidebarMenu,
    SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem, SidebarMenuSub,
    SidebarMenuSubButton, SidebarMenuSubItem, SidebarProvider, SidebarRail, SidebarTrigger,
};

struct NavSection {
    title: &'static str,
    default_open: bool,
    items: &'static [&'static str],
}

const NAV_SECTIONS: &[NavSection] = &[
    NavSection {
        title: "Getting Started",
        default_open: true,
        items: &["Installation", "Project Structure"],
    },
    NavSection {
        title: "Building Your Application",
        default_open: true,
        items: &[
            "Routing",
            "Data Fetching",
            "Rendering",
            "Caching",
            "Styling",
            "Optimizing",
            "Configuring",
            "Testing",
        ],
    },
    NavSection {
        title: "API Reference",
        default_open: false,
        items: &["Components", "File Conventions", "Functions", "CLI"],
    },
    NavSection {
        title: "Architecture",
        default_open: false,
        items: &["Accessibility", "Fast Refresh", "Supported Browsers"],
    },
    NavSection {
        title: "Community",
        default_open: false,
        items: &["Contribution Guide"],
    },
];

/// Sidebar shell with collapsible submenu groups (`+`/`-` indicators) and
/// header search filtering.
#[component]
pub fn Sidebar05() -> Element {
    let mut search_query = use_signal(String::new);
    let mut active_item = use_signal(|| "Data Fetching");

    let query_lower = search_query.read().trim().to_lowercase();
    let current_active = *active_item.read();

    rsx! {
        SidebarProvider {
            Sidebar {
                SidebarHeader {
                    SidebarMenu {
                        SidebarMenuItem {
                            SidebarMenuButton {
                                size: SidebarMenuButtonSize::Lg,
                                div {
                                    class: "flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground",
                                    svg {
                                        xmlns: "http://www.w3.org/2000/svg",
                                        view_box: "0 0 24 24",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "2",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        "aria-hidden": "true",
                                        class: "size-4 shrink-0",
                                        path { d: "M7 2h10" }
                                        path { d: "M5 6h14" }
                                        rect { width: "18", height: "12", x: "3", y: "10", rx: "2" }
                                    }
                                }
                                div { class: "flex flex-col gap-0.5 leading-none",
                                    span { class: "font-medium", "Documentation" }
                                    span { class: "text-xs text-muted-foreground", "v1.0.0" }
                                }
                            }
                        }
                    }
                    div { class: "px-2 pt-1",
                        div { class: "relative",
                            label {
                                r#for: "sidebar-05-search",
                                class: "sr-only",
                                "Search documentation"
                            }
                            SidebarInput {
                                id: "sidebar-05-search",
                                r#type: "search",
                                placeholder: "Search the docs...",
                                value: "{search_query}",
                                class: "pl-8",
                                oninput: move |evt: FormEvent| {
                                    search_query.set(evt.value());
                                },
                            }
                            Search {
                                class: "pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground select-none",
                            }
                        }
                    }
                }
                SidebarContent {
                    SidebarGroup {
                        SidebarMenu {
                            for section in NAV_SECTIONS.iter() {
                                {
                                    let filtered: Vec<&'static str> = section
                                        .items
                                        .iter()
                                        .copied()
                                        .filter(|item| {
                                            query_lower.is_empty()
                                                || item.to_lowercase().contains(&query_lower)
                                        })
                                        .collect();
                                    if filtered.is_empty() {
                                        rsx! {}
                                    } else {
                                        let title = section.title;
                                        rsx! {
                                            Collapsible {
                                                key: "{title}",
                                                default_open: section.default_open,
                                                class: "group/collapsible",
                                                SidebarMenuItem {
                                                    CollapsibleTrigger {
                                                        child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                                            rsx! {
                                                                SidebarMenuButton {
                                                                    attributes: attrs,
                                                                    span { "{title}" }
                                                                    svg {
                                                                        xmlns: "http://www.w3.org/2000/svg",
                                                                        view_box: "0 0 24 24",
                                                                        fill: "none",
                                                                        stroke: "currentColor",
                                                                        stroke_width: "2",
                                                                        stroke_linecap: "round",
                                                                        stroke_linejoin: "round",
                                                                        "aria-hidden": "true",
                                                                        class: "ml-auto size-4 shrink-0 group-data-[state=open]/collapsible:hidden",
                                                                        path { d: "M5 12h14" }
                                                                        path { d: "M12 5v14" }
                                                                    }
                                                                    Minus {
                                                                        class: "ml-auto group-data-[state=closed]/collapsible:hidden",
                                                                    }
                                                                }
                                                            }
                                                        })),
                                                    }
                                                    CollapsibleContent {
                                                        SidebarMenuSub {
                                                            for item in filtered {
                                                                SidebarMenuSubItem { key: "{item}",
                                                                    SidebarMenuSubButton {
                                                                        href: "#",
                                                                        is_active: current_active == item,
                                                                        onclick: move |evt: MouseEvent| {
                                                                            evt.prevent_default();
                                                                            active_item.set(item);
                                                                        },
                                                                        span { "{item}" }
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
                    }
                }
                SidebarRail {}
            }
            SidebarInset {
                header { class: "flex h-16 shrink-0 items-center gap-2 border-b border-border px-4",
                    SidebarTrigger { class: "-ml-1" }
                    Separator {
                        orientation: SeparatorOrientation::Vertical,
                        class: "mr-2 h-4",
                    }
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem { class: "hidden md:block",
                                BreadcrumbLink { href: "#", "Building Your Application" }
                            }
                            BreadcrumbSeparator { class: "hidden md:block" }
                            BreadcrumbItem {
                                BreadcrumbPage { "{current_active}" }
                            }
                        }
                    }
                }
                div { class: "flex flex-1 flex-col gap-4 p-4",
                    div { class: "grid auto-rows-min gap-4 md:grid-cols-3",
                        div { class: "aspect-video rounded-xl bg-muted/50" }
                        div { class: "aspect-video rounded-xl bg-muted/50" }
                        div { class: "aspect-video rounded-xl bg-muted/50" }
                    }
                    div { class: "min-h-64 flex-1 rounded-xl bg-muted/50" }
                }
            }
        }
    }
}

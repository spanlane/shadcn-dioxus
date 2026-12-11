#![forbid(unsafe_code)]

//! `sidebar-02`: Application shell with collapsible navigation sections,
//! rotating `ChevronRight` indicators, and a sticky breadcrumb header.

use dioxus::prelude::*;

use crate::icons::{Check, ChevronRight, ChevronsUpDown, Search};
use crate::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};
use crate::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuAlign, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::ui::separator::{Separator, SeparatorOrientation};
use crate::ui::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarGroupContent, SidebarGroupLabel, SidebarHeader,
    SidebarInput, SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize,
    SidebarMenuItem, SidebarProvider, SidebarRail, SidebarTrigger,
};

const VERSIONS: &[&str] = &["1.0.1", "1.1.0-alpha", "2.0.0-beta1"];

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
];

/// Sidebar shell with collapsible navigation groups and chevron rotation.
#[component]
pub fn Sidebar02() -> Element {
    let mut selected_version = use_signal(|| VERSIONS[0]);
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
                            DropdownMenu {
                                DropdownMenuTrigger {
                                    child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                        let version = *selected_version.read();
                                        rsx! {
                                            SidebarMenuButton {
                                                size: SidebarMenuButtonSize::Lg,
                                                class: "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
                                                attributes: attrs,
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
                                                    span { class: "text-xs text-muted-foreground", "v{version}" }
                                                }
                                                ChevronsUpDown { class: "ml-auto" }
                                            }
                                        }
                                    })),
                                }
                                DropdownMenuContent {
                                    align: DropdownMenuAlign::Start,
                                    class: "w-56",
                                    for &version in VERSIONS.iter() {
                                        {
                                            let is_selected = *selected_version.read() == version;
                                            rsx! {
                                                DropdownMenuItem {
                                                    key: "{version}",
                                                    on_select: move |_| {
                                                        selected_version.set(version);
                                                    },
                                                    "v{version}"
                                                    if is_selected {
                                                        Check { class: "ml-auto" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "px-2 pt-1",
                        div { class: "relative",
                            label {
                                r#for: "sidebar-02-search",
                                class: "sr-only",
                                "Search documentation"
                            }
                            SidebarInput {
                                id: "sidebar-02-search",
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
                SidebarContent { class: "gap-0",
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
                                        SidebarGroup {
                                            SidebarGroupLabel {
                                                class: "group/label text-sm text-sidebar-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground",
                                                CollapsibleTrigger {
                                                    class: "flex w-full items-center gap-2 text-left",
                                                    span { "{title}" }
                                                    ChevronRight {
                                                        class: "ml-auto size-4 transition-transform duration-200 group-data-[state=open]/collapsible:rotate-90",
                                                    }
                                                }
                                            }
                                            CollapsibleContent {
                                                SidebarGroupContent {
                                                    SidebarMenu {
                                                        for item in filtered {
                                                            SidebarMenuItem { key: "{item}",
                                                                SidebarMenuButton {
                                                                    is_active: current_active == item,
                                                                    onclick: move |_| {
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
                SidebarRail {}
            }
            SidebarInset {
                header { class: "sticky top-0 z-10 flex h-16 shrink-0 items-center gap-2 border-b border-border bg-background px-4",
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
                    for idx in 0..8 {
                        div {
                            key: "{idx}",
                            class: "aspect-video h-12 w-full rounded-lg bg-muted/50",
                        }
                    }
                }
            }
        }
    }
}

#![forbid(unsafe_code)]

//! `sidebar-01`: Basic application shell with version switcher dropdown,
//! search input, grouped navigation, and breadcrumb header.

use dioxus::prelude::*;

use crate::icons::{Check, ChevronsUpDown, Search};
use crate::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};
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

struct NavGroup {
    title: &'static str,
    items: &'static [&'static str],
}

const NAV_GROUPS: &[NavGroup] = &[
    NavGroup {
        title: "Getting Started",
        items: &["Installation", "Project Structure"],
    },
    NavGroup {
        title: "Building Your Application",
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
    NavGroup {
        title: "API Reference",
        items: &["Components", "File Conventions", "Functions", "CLI"],
    },
    NavGroup {
        title: "Architecture",
        items: &["Accessibility", "Fast Refresh", "Supported Browsers"],
    },
];

/// Basic sidebar shell featuring a version switcher, search filter, grouped
/// navigation links, and a breadcrumb header.
#[component]
pub fn Sidebar01() -> Element {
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
                                r#for: "sidebar-01-search",
                                class: "sr-only",
                                "Search documentation"
                            }
                            SidebarInput {
                                id: "sidebar-01-search",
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
                    for group in NAV_GROUPS.iter() {
                        {
                            let filtered: Vec<&'static str> = group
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
                                rsx! {
                                    SidebarGroup { key: "{group.title}",
                                        SidebarGroupLabel { "{group.title}" }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_01_mounts_in_virtual_dom() {
        let mut dom = VirtualDom::new(Sidebar01);
        dom.rebuild_in_place();
    }
}

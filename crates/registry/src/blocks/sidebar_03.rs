#![forbid(unsafe_code)]

//! `sidebar-03`: Application shell with a nested `SidebarMenuSub` /
//! `SidebarMenuSubItem` / `SidebarMenuSubButton` navigation tree.

use dioxus::prelude::*;

use crate::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};
use crate::ui::separator::{Separator, SeparatorOrientation};
use crate::ui::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarHeader, SidebarInset, SidebarMenu,
    SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem, SidebarMenuSub,
    SidebarMenuSubButton, SidebarMenuSubItem, SidebarProvider, SidebarRail, SidebarTrigger,
};

struct NavTreeNode {
    title: &'static str,
    children: &'static [&'static str],
}

const NAV_TREE: &[NavTreeNode] = &[
    NavTreeNode {
        title: "Getting Started",
        children: &["Installation", "Project Structure"],
    },
    NavTreeNode {
        title: "Building Your Application",
        children: &[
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
    NavTreeNode {
        title: "API Reference",
        children: &["Components", "File Conventions", "Functions", "CLI"],
    },
    NavTreeNode {
        title: "Architecture",
        children: &["Accessibility", "Fast Refresh", "Supported Browsers"],
    },
    NavTreeNode {
        title: "Community",
        children: &["Contribution Guide"],
    },
];

/// Sidebar shell with two-level nested navigation tree items.
#[component]
pub fn Sidebar03() -> Element {
    let mut active_page = use_signal(|| "Data Fetching");
    let current_page = *active_page.read();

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
                }
                SidebarContent {
                    SidebarGroup {
                        SidebarMenu {
                            for node in NAV_TREE.iter() {
                                SidebarMenuItem { key: "{node.title}",
                                    SidebarMenuButton {
                                        class: "font-medium",
                                        onclick: move |_| {
                                            if let Some(&first) = node.children.first() {
                                                active_page.set(first);
                                            }
                                        },
                                        span { "{node.title}" }
                                    }
                                    if !node.children.is_empty() {
                                        SidebarMenuSub {
                                            for &child_label in node.children.iter() {
                                                SidebarMenuSubItem { key: "{child_label}",
                                                    SidebarMenuSubButton {
                                                        href: "#",
                                                        is_active: current_page == child_label,
                                                        onclick: move |evt: MouseEvent| {
                                                            evt.prevent_default();
                                                            active_page.set(child_label);
                                                        },
                                                        span { "{child_label}" }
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
                                BreadcrumbPage { "{current_page}" }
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

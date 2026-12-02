#![forbid(unsafe_code)]

//! `sidebar-04`: Floating sidebar variant (`SidebarVariant::Floating`) paired
//! with a `SidebarInset` content grid.

use dioxus::prelude::*;

use crate::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};
use crate::ui::separator::{Separator, SeparatorOrientation};
use crate::ui::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarHeader, SidebarInset, SidebarMenu,
    SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem, SidebarMenuSub,
    SidebarMenuSubButton, SidebarMenuSubItem, SidebarProvider, SidebarTrigger, SidebarVariant,
};

struct NavSection {
    title: &'static str,
    items: &'static [&'static str],
}

const NAV_SECTIONS: &[NavSection] = &[
    NavSection {
        title: "Getting Started",
        items: &["Installation", "Project Structure"],
    },
    NavSection {
        title: "Building Your Application",
        items: &["Routing", "Data Fetching", "Rendering", "Caching", "Styling"],
    },
    NavSection {
        title: "API Reference",
        items: &["Components", "File Conventions", "Functions"],
    },
    NavSection {
        title: "Architecture",
        items: &["Accessibility", "Fast Refresh", "Supported Browsers"],
    },
];

/// Floating-panel sidebar shell (`SidebarVariant::Floating`) with a responsive
/// inset content grid.
#[component]
pub fn Sidebar04() -> Element {
    let mut active_page = use_signal(|| "Data Fetching");
    let current_page = *active_page.read();

    rsx! {
        SidebarProvider {
            style: "--sidebar-width: 19rem;",
            Sidebar {
                variant: SidebarVariant::Floating,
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
                        SidebarMenu { class: "gap-2",
                            for section in NAV_SECTIONS.iter() {
                                SidebarMenuItem { key: "{section.title}",
                                    SidebarMenuButton {
                                        class: "font-medium",
                                        onclick: move |_| {
                                            if let Some(&first) = section.items.first() {
                                                active_page.set(first);
                                            }
                                        },
                                        span { "{section.title}" }
                                    }
                                    if !section.items.is_empty() {
                                        SidebarMenuSub { class: "ml-0 border-l-0 px-1.5",
                                            for &item in section.items.iter() {
                                                SidebarMenuSubItem { key: "{item}",
                                                    SidebarMenuSubButton {
                                                        href: "#",
                                                        is_active: current_page == item,
                                                        onclick: move |evt: MouseEvent| {
                                                            evt.prevent_default();
                                                            active_page.set(item);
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
            SidebarInset {
                header { class: "flex h-16 shrink-0 items-center gap-2 px-4",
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
                div { class: "flex flex-1 flex-col gap-4 p-4 pt-0",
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

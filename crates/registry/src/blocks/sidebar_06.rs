#![forbid(unsafe_code)]

//! `sidebar-06`: Application shell with dropdown submenus (`DropdownMenu`)
//! and an opt-in promo `Card` inside `SidebarFooter`.

use dioxus::prelude::*;

use crate::icons::MoreHorizontal;
use crate::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};
use crate::ui::button::{Button, ButtonSize};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuAlign, DropdownMenuContent, DropdownMenuItem, DropdownMenuSide,
    DropdownMenuTrigger,
};
use crate::ui::separator::{Separator, SeparatorOrientation};
use crate::ui::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarHeader, SidebarInput,
    SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem,
    SidebarProvider, SidebarRail, SidebarTrigger,
};

struct NavDropdown {
    title: &'static str,
    items: &'static [&'static str],
}

const NAV_DROPDOWNS: &[NavDropdown] = &[
    NavDropdown {
        title: "Getting Started",
        items: &["Installation", "Project Structure"],
    },
    NavDropdown {
        title: "Building Your Application",
        items: &["Routing", "Data Fetching", "Rendering", "Caching", "Styling"],
    },
    NavDropdown {
        title: "API Reference",
        items: &["Components", "File Conventions", "Functions", "CLI"],
    },
    NavDropdown {
        title: "Architecture",
        items: &["Accessibility", "Fast Refresh", "Supported Browsers"],
    },
];

/// Sidebar shell with dropdown-based navigation submenus and a footer opt-in
/// newsletter card.
#[component]
pub fn Sidebar06() -> Element {
    let mut active_item = use_signal(|| "Data Fetching");
    let mut email = use_signal(String::new);
    let mut subscribed = use_signal(|| false);

    let current_active = *active_item.read();
    let is_subscribed = *subscribed.read();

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
                            for group in NAV_DROPDOWNS.iter() {
                                {
                                    let title = group.title;
                                    rsx! {
                                        DropdownMenu { key: "{title}",
                                            SidebarMenuItem {
                                                DropdownMenuTrigger {
                                                    child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                                        rsx! {
                                                            SidebarMenuButton {
                                                                class: "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
                                                                attributes: attrs,
                                                                span { "{title}" }
                                                                MoreHorizontal { class: "ml-auto" }
                                                            }
                                                        }
                                                    })),
                                                }
                                                DropdownMenuContent {
                                                    side: Some(DropdownMenuSide::Right),
                                                    align: DropdownMenuAlign::Start,
                                                    class: "min-w-56 rounded-lg",
                                                    for &item in group.items.iter() {
                                                        DropdownMenuItem {
                                                            key: "{item}",
                                                            on_select: move |_| {
                                                                active_item.set(item);
                                                            },
                                                            "{item}"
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
                SidebarFooter {
                    div { class: "p-1",
                        Card { class: "gap-2 py-4 shadow-none",
                            CardHeader {
                                has_description: true,
                                class: "px-4",
                                CardTitle { class: "text-sm", "Subscribe to our newsletter" }
                                CardDescription {
                                    "Opt-in to receive updates and news about the sidebar."
                                }
                            }
                            CardContent { class: "px-4",
                                if is_subscribed {
                                    p { class: "text-xs text-muted-foreground",
                                        "Thanks for subscribing."
                                    }
                                } else {
                                    div { class: "grid gap-2.5",
                                        SidebarInput {
                                            r#type: "email",
                                            placeholder: "Email",
                                            value: "{email}",
                                            oninput: move |evt: FormEvent| {
                                                email.set(evt.value());
                                            },
                                        }
                                        Button {
                                            size: ButtonSize::Sm,
                                            class: "w-full bg-sidebar-primary text-sidebar-primary-foreground shadow-none",
                                            on_click: move |_| {
                                                if !email.read().trim().is_empty() {
                                                    subscribed.set(true);
                                                }
                                            },
                                            "Subscribe"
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

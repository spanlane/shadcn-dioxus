#![forbid(unsafe_code)]

//! `sidebar-07`: Icon-collapsible sidebar rail (`SidebarCollapsible::Icon` +
//! `SidebarRail`) with team switcher `DropdownMenu`, collapsible main nav,
//! projects list, and user `Avatar` footer menu.

use dioxus::prelude::*;

use crate::icons::{Check, ChevronRight, ChevronsUpDown, MoreHorizontal};
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarSize};
use crate::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};
use crate::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuAlign, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSide,
    DropdownMenuTrigger,
};
use crate::ui::separator::{Separator, SeparatorOrientation};
use crate::ui::sidebar::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel,
    SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuAction, SidebarMenuButton,
    SidebarMenuButtonSize, SidebarMenuItem, SidebarMenuSub, SidebarMenuSubButton,
    SidebarMenuSubItem, SidebarProvider, SidebarRail, SidebarTrigger,
};

struct TeamItem {
    name: &'static str,
    plan: &'static str,
    initials: &'static str,
    shortcut: &'static str,
}

const TEAMS: &[TeamItem] = &[
    TeamItem {
        name: "Acme Inc",
        plan: "Enterprise",
        initials: "AI",
        shortcut: "⌘1",
    },
    TeamItem {
        name: "Acme Corp.",
        plan: "Startup",
        initials: "AC",
        shortcut: "⌘2",
    },
    TeamItem {
        name: "Evil Corp.",
        plan: "Free",
        initials: "EC",
        shortcut: "⌘3",
    },
];

struct NavMainItem {
    title: &'static str,
    default_open: bool,
    items: &'static [&'static str],
}

const NAV_MAIN: &[NavMainItem] = &[
    NavMainItem {
        title: "Playground",
        default_open: true,
        items: &["History", "Starred", "Settings"],
    },
    NavMainItem {
        title: "Models",
        default_open: false,
        items: &["Genesis", "Explorer", "Quantum"],
    },
    NavMainItem {
        title: "Documentation",
        default_open: false,
        items: &["Introduction", "Get Started", "Tutorials", "Changelog"],
    },
    NavMainItem {
        title: "Settings",
        default_open: false,
        items: &["General", "Team", "Billing", "Limits"],
    },
];

const PROJECTS: &[&str] = &["Design Engineering", "Sales & Marketing", "Travel"];

/// Icon-collapsible sidebar shell with team switcher, collapsible main nav,
/// project quick links, and user avatar dropdown menu.
#[component]
pub fn Sidebar07() -> Element {
    let mut active_team = use_signal(|| 0_usize);
    let mut active_page = use_signal(|| "History");

    let current_page = *active_page.read();

    rsx! {
        SidebarProvider {
            Sidebar {
                collapsible: SidebarCollapsible::Icon,
                SidebarHeader {
                    SidebarMenu {
                        SidebarMenuItem {
                            DropdownMenu {
                                DropdownMenuTrigger {
                                    child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                        let team = &TEAMS[*active_team.read()];
                                        rsx! {
                                            SidebarMenuButton {
                                                size: SidebarMenuButtonSize::Lg,
                                                class: "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
                                                attributes: attrs,
                                                div {
                                                    class: "flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-xs font-semibold text-sidebar-primary-foreground",
                                                    "{team.initials}"
                                                }
                                                div { class: "grid flex-1 text-left text-sm leading-tight",
                                                    span { class: "truncate font-medium", "{team.name}" }
                                                    span { class: "truncate text-xs text-muted-foreground", "{team.plan}" }
                                                }
                                                ChevronsUpDown { class: "ml-auto" }
                                            }
                                        }
                                    })),
                                }
                                DropdownMenuContent {
                                    side: Some(DropdownMenuSide::Right),
                                    align: DropdownMenuAlign::Start,
                                    side_offset: 4.0,
                                    class: "min-w-56 rounded-lg",
                                    DropdownMenuLabel { class: "text-xs text-muted-foreground",
                                        "Teams"
                                    }
                                    for (idx, team) in TEAMS.iter().enumerate() {
                                        {
                                            let is_current = *active_team.read() == idx;
                                            rsx! {
                                                DropdownMenuItem {
                                                    key: "{team.name}",
                                                    class: "gap-2 p-2",
                                                    on_select: move |_| {
                                                        active_team.set(idx);
                                                    },
                                                    div { class: "flex size-6 items-center justify-center rounded-md border border-border text-xs font-medium",
                                                        "{team.initials}"
                                                    }
                                                    span { "{team.name}" }
                                                    if is_current {
                                                        Check { class: "ml-auto size-4" }
                                                    } else {
                                                        DropdownMenuShortcut { "{team.shortcut}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    DropdownMenuSeparator {}
                                    DropdownMenuItem { class: "gap-2 p-2",
                                        div { class: "flex size-6 items-center justify-center rounded-md border border-border bg-transparent",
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
                                                path { d: "M5 12h14" }
                                                path { d: "M12 5v14" }
                                            }
                                        }
                                        div { class: "font-medium text-muted-foreground", "Add team" }
                                    }
                                }
                            }
                        }
                    }
                }
                SidebarContent {
                    SidebarGroup {
                        SidebarGroupLabel { "Platform" }
                        SidebarMenu {
                            for (section_idx, section) in NAV_MAIN.iter().enumerate() {
                                {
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
                                                                tooltip: title,
                                                                attributes: attrs,
                                                                NavCategoryIcon { index: section_idx }
                                                                span { "{title}" }
                                                                ChevronRight {
                                                                    class: "ml-auto transition-transform duration-200 group-data-[state=open]/collapsible:rotate-90",
                                                                }
                                                            }
                                                        }
                                                    })),
                                                }
                                                CollapsibleContent {
                                                    SidebarMenuSub {
                                                        for &sub_item in section.items.iter() {
                                                            SidebarMenuSubItem { key: "{sub_item}",
                                                                SidebarMenuSubButton {
                                                                    href: "#",
                                                                    is_active: current_page == sub_item,
                                                                    onclick: move |evt: MouseEvent| {
                                                                        evt.prevent_default();
                                                                        active_page.set(sub_item);
                                                                    },
                                                                    span { "{sub_item}" }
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
                    SidebarGroup { class: "group-data-[collapsible=icon]:hidden",
                        SidebarGroupLabel { "Projects" }
                        SidebarMenu {
                            for &project in PROJECTS.iter() {
                                SidebarMenuItem { key: "{project}",
                                    SidebarMenuButton {
                                        has_action: true,
                                        is_active: current_page == project,
                                        onclick: move |_| {
                                            active_page.set(project);
                                        },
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
                                            path { d: "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" }
                                        }
                                        span { "{project}" }
                                    }
                                    DropdownMenu {
                                        DropdownMenuTrigger {
                                            child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                                rsx! {
                                                    SidebarMenuAction {
                                                        show_on_hover: true,
                                                        attributes: attrs,
                                                        MoreHorizontal {}
                                                        span { class: "sr-only", "More" }
                                                    }
                                                }
                                            })),
                                        }
                                        DropdownMenuContent {
                                            side: Some(DropdownMenuSide::Right),
                                            align: DropdownMenuAlign::Start,
                                            class: "w-48 rounded-lg",
                                            DropdownMenuItem {
                                                on_select: move |_| {
                                                    active_page.set(project);
                                                },
                                                "View Project"
                                            }
                                            DropdownMenuItem { "Share Project" }
                                            DropdownMenuSeparator {}
                                            DropdownMenuItem { "Delete Project" }
                                        }
                                    }
                                }
                            }
                            SidebarMenuItem {
                                SidebarMenuButton { class: "text-sidebar-foreground/70",
                                    MoreHorizontal { class: "text-sidebar-foreground/70" }
                                    span { "More" }
                                }
                            }
                        }
                    }
                }
                SidebarFooter {
                    SidebarMenu {
                        SidebarMenuItem {
                            DropdownMenu {
                                DropdownMenuTrigger {
                                    child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                        rsx! {
                                            SidebarMenuButton {
                                                size: SidebarMenuButtonSize::Lg,
                                                class: "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
                                                attributes: attrs,
                                                Avatar {
                                                    size: AvatarSize::Default,
                                                    class: "size-8 rounded-lg",
                                                    AvatarFallback { class: "rounded-lg", "CN" }
                                                }
                                                div { class: "grid flex-1 text-left text-sm leading-tight",
                                                    span { class: "truncate font-medium", "shadcn" }
                                                    span { class: "truncate text-xs text-muted-foreground", "m@example.com" }
                                                }
                                                ChevronsUpDown { class: "ml-auto size-4" }
                                            }
                                        }
                                    })),
                                }
                                DropdownMenuContent {
                                    side: Some(DropdownMenuSide::Right),
                                    align: DropdownMenuAlign::End,
                                    side_offset: 4.0,
                                    class: "min-w-56 rounded-lg",
                                    DropdownMenuLabel { class: "p-0 font-normal",
                                        div { class: "flex items-center gap-2 px-1 py-1.5 text-left text-sm",
                                            Avatar {
                                                size: AvatarSize::Default,
                                                class: "size-8 rounded-lg",
                                                AvatarFallback { class: "rounded-lg", "CN" }
                                            }
                                            div { class: "grid flex-1 text-left text-sm leading-tight",
                                                span { class: "truncate font-medium", "shadcn" }
                                                span { class: "truncate text-xs text-muted-foreground", "m@example.com" }
                                            }
                                        }
                                    }
                                    DropdownMenuSeparator {}
                                    DropdownMenuGroup {
                                        DropdownMenuItem { "Upgrade to Pro" }
                                    }
                                    DropdownMenuSeparator {}
                                    DropdownMenuGroup {
                                        DropdownMenuItem { "Account" }
                                        DropdownMenuItem { "Billing" }
                                        DropdownMenuItem { "Notifications" }
                                    }
                                    DropdownMenuSeparator {}
                                    DropdownMenuItem { "Log out" }
                                }
                            }
                        }
                    }
                }
                SidebarRail {}
            }
            SidebarInset {
                header { class: "flex h-16 shrink-0 items-center gap-2 border-b border-border px-4 transition-[width,height] ease-linear",
                    SidebarTrigger { class: "-ml-1" }
                    Separator {
                        orientation: SeparatorOrientation::Vertical,
                        class: "mr-2 h-4",
                    }
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem { class: "hidden md:block",
                                BreadcrumbLink { href: "#", "Platform" }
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

#[component]
fn NavCategoryIcon(index: usize) -> Element {
    match index {
        0 => rsx! {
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
                polyline { points: "4 17 10 11 4 5" }
                line { x1: "12", x2: "20", y1: "19", y2: "19" }
            }
        },
        1 => rsx! {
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
                rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
                path { d: "M9 9h6v6H9z" }
            }
        },
        2 => rsx! {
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
                path { d: "M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z" }
                path { d: "M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z" }
            }
        },
        _ => rsx! {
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
                circle { cx: "12", cy: "12", r: "3" }
                path { d: "M12 2v3" }
                path { d: "M12 19v3" }
                path { d: "m4.93 4.93 2.12 2.12" }
                path { d: "m16.95 16.95 2.12 2.12" }
                path { d: "M2 12h3" }
                path { d: "M19 12h3" }
                path { d: "m4.93 19.07 2.12-2.12" }
                path { d: "m16.95 7.05 2.12-2.12" }
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_07_mounts_in_virtual_dom() {
        let mut dom = VirtualDom::new(Sidebar07);
        dom.rebuild_in_place();
    }
}

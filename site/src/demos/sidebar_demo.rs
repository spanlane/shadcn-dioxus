use dioxus::prelude::*;
use shadcn_dioxus::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarGroup, SidebarGroupContent,
    SidebarGroupLabel, SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuItem,
    SidebarMenuSkeleton, SidebarProvider, SidebarTrigger,
};

#[component]
pub fn SidebarDemo() -> Element {
    let mut open = use_signal(|| true);
    let state_label = if open() { "expanded" } else { "collapsed" };

    rsx! {
        SidebarProvider {
            class: "relative min-h-[320px] w-full overflow-hidden rounded-lg border",
            open: Some(open()),
            on_open_change: move |next: bool| open.set(next),
            Sidebar {
                class: "absolute inset-y-0 h-full",
                collapsible: SidebarCollapsible::Icon,
                SidebarContent {
                    SidebarGroup {
                        SidebarGroupLabel { "Application" }
                        SidebarGroupContent {
                            SidebarMenu {
                                SidebarMenuItem {
                                    SidebarMenuButton {
                                        is_active: true,
                                        tooltip: "Overview",
                                        span { "Overview" }
                                    }
                                }
                                SidebarMenuItem {
                                    SidebarMenuButton {
                                        tooltip: "Inbox",
                                        span { "Inbox" }
                                    }
                                }
                                SidebarMenuItem {
                                    SidebarMenuButton {
                                        tooltip: "Settings",
                                        span { "Settings" }
                                    }
                                }
                                SidebarMenuItem {
                                    SidebarMenuSkeleton {
                                        show_icon: true,
                                        seed: Some(0),
                                    }
                                }
                            }
                        }
                    }
                }
            }
            SidebarInset {
                header {
                    class: "flex h-12 items-center gap-2 border-b px-4",
                    SidebarTrigger {}
                    span {
                        class: "text-sm font-medium",
                        "Workspace"
                    }
                }
                div {
                    class: "flex flex-1 flex-col gap-2 p-4 text-sm text-muted-foreground",
                    p { "Toggle the sidebar with the trigger button or Cmd/Ctrl+B." }
                    p {
                        class: "text-xs",
                        "Sidebar state: {state_label}"
                    }
                }
            }
        }
    }
}

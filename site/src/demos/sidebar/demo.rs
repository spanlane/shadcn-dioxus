use dioxus::prelude::*;
use dioxus_icons::lucide::{Calendar, House, Inbox, Search, Settings};
use shadcn_dioxus::{Sidebar, SidebarCollapsible};

#[component]
pub fn SidebarDemo() -> Element {
    let mut open = use_signal(|| true);
    let mut active_item = use_signal(|| "Home");
    let state_label = if open() { "expanded" } else { "collapsed" };

    rsx! {
        Sidebar::Provider {
            class: "relative min-h-[360px] w-full overflow-hidden rounded-lg border",
            open: Some(open()),
            on_open_change: move |next: bool| open.set(next),
            Sidebar::Root {
                class: "absolute inset-y-0 h-full",
                collapsible: SidebarCollapsible::Icon,
                Sidebar::Header {
                    Sidebar::Menu {
                        Sidebar::MenuItem {
                            Sidebar::MenuButton {
                                tooltip: "Acme Inc",
                                span { class: "font-semibold", "Acme Inc" }
                            }
                        }
                    }
                }
                Sidebar::Content {
                    Sidebar::Group {
                        Sidebar::GroupLabel { "Application" }
                        Sidebar::GroupContent {
                            Sidebar::Menu {
                                Sidebar::MenuItem {
                                    Sidebar::MenuButton {
                                        is_active: active_item() == "Home",
                                        tooltip: "Home",
                                        onclick: move |_| active_item.set("Home"),
                                        House { class: "size-4", "aria-hidden": "true" }
                                        span { "Home" }
                                    }
                                }
                                Sidebar::MenuItem {
                                    Sidebar::MenuButton {
                                        is_active: active_item() == "Inbox",
                                        tooltip: "Inbox",
                                        onclick: move |_| active_item.set("Inbox"),
                                        Inbox { class: "size-4", "aria-hidden": "true" }
                                        span { "Inbox" }
                                    }
                                    Sidebar::MenuBadge { "24" }
                                }
                                Sidebar::MenuItem {
                                    Sidebar::MenuButton {
                                        is_active: active_item() == "Calendar",
                                        tooltip: "Calendar",
                                        onclick: move |_| active_item.set("Calendar"),
                                        Calendar { class: "size-4", "aria-hidden": "true" }
                                        span { "Calendar" }
                                    }
                                }
                                Sidebar::MenuItem {
                                    Sidebar::MenuButton {
                                        is_active: active_item() == "Search",
                                        tooltip: "Search",
                                        onclick: move |_| active_item.set("Search"),
                                        Search { class: "size-4", "aria-hidden": "true" }
                                        span { "Search" }
                                    }
                                }
                                Sidebar::MenuItem {
                                    Sidebar::MenuButton {
                                        is_active: active_item() == "Settings",
                                        tooltip: "Settings",
                                        onclick: move |_| active_item.set("Settings"),
                                        Settings { class: "size-4", "aria-hidden": "true" }
                                        span { "Settings" }
                                    }
                                }
                            }
                        }
                    }
                }
                Sidebar::Footer {
                    Sidebar::Menu {
                        Sidebar::MenuItem {
                            Sidebar::MenuButton {
                                tooltip: "Settings",
                                onclick: move |_| active_item.set("Settings"),
                                Settings { class: "size-4", "aria-hidden": "true" }
                                span { "Workspace Settings" }
                            }
                        }
                    }
                }
                Sidebar::Rail {}
            }
            Sidebar::Inset {
                header {
                    class: "flex h-12 items-center gap-2 border-b px-4",
                    Sidebar::Trigger {}
                    span {
                        class: "text-sm font-medium",
                        "{active_item}"
                    }
                }
                div {
                    class: "flex flex-1 flex-col gap-2 p-4 text-sm text-muted-foreground",
                    p { "Click the trigger, drag the edge rail, or press Cmd/Ctrl+B to collapse the sidebar to icons." }
                    p {
                        class: "text-xs",
                        "Sidebar state: {state_label}"
                    }
                }
            }
        }
    }
}

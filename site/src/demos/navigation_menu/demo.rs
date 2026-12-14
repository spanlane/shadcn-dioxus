use dioxus::prelude::*;
use dioxus_icons::lucide::{CircleAlert, CircleCheck, CircleDashed};
use shadcn_dioxus::{
    NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuList, NavigationMenuTrigger, navigation_menu_trigger_style,
};

const COMPONENTS: &[(&str, &str, &str)] = &[
    (
        "Alert Dialog",
        "/docs/components/alert-dialog",
        "A modal dialog that interrupts the user with important content and expects a response.",
    ),
    (
        "Hover Card",
        "/docs/components/hover-card",
        "For sighted users to preview content available behind a link.",
    ),
    (
        "Progress",
        "/docs/components/progress",
        "Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.",
    ),
    (
        "Scroll-area",
        "/docs/components/scroll-area",
        "Visually or semantically separates content.",
    ),
    (
        "Tabs",
        "/docs/components/tabs",
        "A set of layered sections of content—known as tab panels—that are displayed one at a time.",
    ),
    (
        "Tooltip",
        "/docs/components/tooltip",
        "A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it.",
    ),
];

#[component]
fn NavListItem(title: &'static str, href: &'static str, description: &'static str) -> Element {
    rsx! {
        li {
            NavigationMenuLink { href: href,
                div { class: "flex flex-col gap-1 text-sm",
                    div { class: "leading-none font-medium", "{title}" }
                    div { class: "line-clamp-2 text-muted-foreground", "{description}" }
                }
            }
        }
    }
}

#[component]
pub fn NavigationMenuDemo() -> Element {
    rsx! {
        NavigationMenu {
            NavigationMenuList {
                NavigationMenuItem { value: "getting-started",
                    NavigationMenuTrigger { "Getting started" }
                    NavigationMenuContent {
                        ul { class: "w-96",
                            NavListItem {
                                href: "/docs",
                                title: "Introduction",
                                description: "Re-usable components built with Tailwind CSS.",
                            }
                            NavListItem {
                                href: "/docs/installation",
                                title: "Installation",
                                description: "How to install dependencies and structure your app.",
                            }
                            NavListItem {
                                href: "/docs/components/typography",
                                title: "Typography",
                                description: "Styles for headings, paragraphs, lists...etc",
                            }
                        }
                    }
                }
                NavigationMenuItem { value: "components", class: "hidden md:flex",
                    NavigationMenuTrigger { "Components" }
                    NavigationMenuContent {
                        ul { class: "grid w-[400px] gap-2 md:w-[500px] md:grid-cols-2 lg:w-[600px]",
                            for (title, href, description) in COMPONENTS {
                                NavListItem {
                                    key: "{title}",
                                    title: *title,
                                    href: *href,
                                    description: *description,
                                }
                            }
                        }
                    }
                }
                NavigationMenuItem { value: "with-icon",
                    NavigationMenuTrigger { "With Icon" }
                    NavigationMenuContent {
                        ul { class: "grid w-[200px]",
                            li {
                                NavigationMenuLink {
                                    href: "#",
                                    class: "flex-row items-center gap-2",
                                    CircleAlert { "aria-hidden": "true" }
                                    "Backlog"
                                }
                                NavigationMenuLink {
                                    href: "#",
                                    class: "flex-row items-center gap-2",
                                    CircleDashed { "aria-hidden": "true" }
                                    "To Do"
                                }
                                NavigationMenuLink {
                                    href: "#",
                                    class: "flex-row items-center gap-2",
                                    CircleCheck { "aria-hidden": "true" }
                                    "Done"
                                }
                            }
                        }
                    }
                }
                NavigationMenuItem { value: "docs",
                    NavigationMenuLink {
                        href: "/docs",
                        class: navigation_menu_trigger_style(),
                        "Docs"
                    }
                }
            }
        }
    }
}

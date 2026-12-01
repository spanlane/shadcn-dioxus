use dioxus::prelude::*;
use shadcn_dioxus::{
    NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuList, NavigationMenuTrigger, navigation_menu_trigger_style,
};

#[component]
pub fn NavigationMenuDemo() -> Element {
    let trigger_link_class = navigation_menu_trigger_style();

    rsx! {
        NavigationMenu {
            NavigationMenuList {
                NavigationMenuItem {
                    value: "getting-started",
                    NavigationMenuTrigger { "Getting started" }
                    NavigationMenuContent {
                        ul {
                            class: "grid w-[360px] gap-2 p-2 md:w-[440px] md:grid-cols-2",
                            li {
                                NavigationMenuLink {
                                    href: "#introduction",
                                    class: "block select-none space-y-1 rounded-md p-3 leading-none no-underline outline-none transition-colors hover:bg-accent hover:text-accent-foreground",
                                    div { class: "text-sm font-medium leading-none", "Introduction" }
                                    p {
                                        class: "line-clamp-2 text-xs leading-snug text-muted-foreground",
                                        "Re-usable Dioxus UI primitives built with monoxus and Tailwind CSS."
                                    }
                                }
                            }
                            li {
                                NavigationMenuLink {
                                    href: "#installation",
                                    class: "block select-none space-y-1 rounded-md p-3 leading-none no-underline outline-none transition-colors hover:bg-accent hover:text-accent-foreground",
                                    div { class: "text-sm font-medium leading-none", "Installation" }
                                    p {
                                        class: "line-clamp-2 text-xs leading-snug text-muted-foreground",
                                        "Add copy-pasteable Rust components to your workspace."
                                    }
                                }
                            }
                        }
                    }
                }
                NavigationMenuItem {
                    value: "components",
                    NavigationMenuTrigger { "Components" }
                    NavigationMenuContent {
                        ul {
                            class: "grid w-[360px] gap-2 p-2 md:w-[440px] md:grid-cols-2",
                            li {
                                NavigationMenuLink {
                                    href: "#alert-dialog",
                                    class: "block select-none space-y-1 rounded-md p-3 leading-none no-underline outline-none transition-colors hover:bg-accent hover:text-accent-foreground",
                                    div { class: "text-sm font-medium leading-none", "Alert Dialog" }
                                    p {
                                        class: "line-clamp-2 text-xs leading-snug text-muted-foreground",
                                        "A modal dialog that interrupts the user with important content."
                                    }
                                }
                            }
                            li {
                                NavigationMenuLink {
                                    href: "#tooltip",
                                    class: "block select-none space-y-1 rounded-md p-3 leading-none no-underline outline-none transition-colors hover:bg-accent hover:text-accent-foreground",
                                    div { class: "text-sm font-medium leading-none", "Tooltip" }
                                    p {
                                        class: "line-clamp-2 text-xs leading-snug text-muted-foreground",
                                        "A popup that displays information related to an element on hover."
                                    }
                                }
                            }
                        }
                    }
                }
                NavigationMenuItem {
                    NavigationMenuLink {
                        href: "#docs",
                        class: trigger_link_class,
                        "Documentation"
                    }
                }
            }
        }
    }
}

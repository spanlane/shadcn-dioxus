use dioxus::prelude::*;
use shadcn_dioxus::{NavigationMenu, navigation_menu_trigger_style};

#[component]
pub fn NavigationMenuSimple() -> Element {
    rsx! {
        NavigationMenu::Root {
            NavigationMenu::List {
                NavigationMenu::Item { value: "guides",
                    NavigationMenu::Trigger { "Guides" }
                    NavigationMenu::Content {
                        ul { class: "grid w-48 gap-1 p-1",
                            li {
                                NavigationMenu::Link { href: "/docs", "Introduction" }
                            }
                            li {
                                NavigationMenu::Link { href: "/docs/installation", "Installation" }
                            }
                            li {
                                NavigationMenu::Link { href: "/docs/theming", "Theming" }
                            }
                        }
                    }
                }
                NavigationMenu::Item { value: "components",
                    NavigationMenu::Link {
                        href: "/docs/components",
                        class: navigation_menu_trigger_style(),
                        "Components"
                    }
                }
                NavigationMenu::Item { value: "blocks",
                    NavigationMenu::Link {
                        href: "/blocks",
                        class: navigation_menu_trigger_style(),
                        "Blocks"
                    }
                }
            }
        }
    }
}

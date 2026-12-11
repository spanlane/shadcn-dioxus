use dioxus::prelude::*;
use shadcn_dioxus::{
    NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuList, NavigationMenuTrigger, navigation_menu_trigger_style,
};

#[component]
pub fn NavigationMenuSimple() -> Element {
    rsx! {
        NavigationMenu { viewport: false,
            NavigationMenuList {
                NavigationMenuItem { value: "guides",
                    NavigationMenuTrigger { "Guides" }
                    NavigationMenuContent {
                        ul { class: "grid w-48 gap-1 p-1",
                            li {
                                NavigationMenuLink { href: "/docs", "Introduction" }
                            }
                            li {
                                NavigationMenuLink { href: "/docs/installation", "Installation" }
                            }
                            li {
                                NavigationMenuLink { href: "/docs/theming", "Theming" }
                            }
                        }
                    }
                }
                NavigationMenuItem { value: "components",
                    NavigationMenuLink {
                        href: "/docs/components",
                        class: navigation_menu_trigger_style(),
                        "Components"
                    }
                }
                NavigationMenuItem { value: "blocks",
                    NavigationMenuLink {
                        href: "/blocks",
                        class: navigation_menu_trigger_style(),
                        "Blocks"
                    }
                }
            }
        }
    }
}

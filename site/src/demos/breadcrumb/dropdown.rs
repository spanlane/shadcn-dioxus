use dioxus::prelude::*;
use dioxus_icons::lucide::Dot;
use shadcn_dioxus::icons::ChevronDown;
use shadcn_dioxus::{Breadcrumb, DropdownMenu, DropdownMenuAlign};

#[component]
pub fn BreadcrumbDropdown() -> Element {
    rsx! {
        Breadcrumb::Root {
            Breadcrumb::List {
                Breadcrumb::Item {
                    Breadcrumb::Link { href: "#home", "Home" }
                }
                Breadcrumb::Separator {
                    Dot { class: "size-4", "aria-hidden": "true" }
                }
                Breadcrumb::Item {
                    DropdownMenu::Root {
                        DropdownMenu::Trigger { class: "flex items-center gap-1",
                            "Components"
                            ChevronDown { class: "size-3.5" }
                        }
                        DropdownMenu::Content { align: DropdownMenuAlign::Start,
                            DropdownMenu::Group {
                                DropdownMenu::Item { "Documentation" }
                                DropdownMenu::Item { "Themes" }
                                DropdownMenu::Item { "GitHub" }
                            }
                        }
                    }
                }
                Breadcrumb::Separator {
                    Dot { class: "size-4", "aria-hidden": "true" }
                }
                Breadcrumb::Item {
                    Breadcrumb::Page { "Breadcrumb" }
                }
            }
        }
    }
}

use dioxus::prelude::*;
use dioxus_icons::lucide::Dot;
use shadcn_dioxus::icons::ChevronDown;
use shadcn_dioxus::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator, DropdownMenu, DropdownMenuAlign, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuItem, DropdownMenuTrigger,
};

#[component]
pub fn BreadcrumbDropdown() -> Element {
    rsx! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink { href: "#home", "Home" }
                }
                BreadcrumbSeparator {
                    Dot { class: "size-4", "aria-hidden": "true" }
                }
                BreadcrumbItem {
                    DropdownMenu {
                        DropdownMenuTrigger { class: "flex items-center gap-1",
                            "Components"
                            ChevronDown { class: "size-3.5" }
                        }
                        DropdownMenuContent { align: DropdownMenuAlign::Start,
                            DropdownMenuGroup {
                                DropdownMenuItem { "Documentation" }
                                DropdownMenuItem { "Themes" }
                                DropdownMenuItem { "GitHub" }
                            }
                        }
                    }
                }
                BreadcrumbSeparator {
                    Dot { class: "size-4", "aria-hidden": "true" }
                }
                BreadcrumbItem {
                    BreadcrumbPage { "Breadcrumb" }
                }
            }
        }
    }
}

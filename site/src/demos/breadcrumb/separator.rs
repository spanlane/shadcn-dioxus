use dioxus::prelude::*;
use dioxus_icons::lucide::Dot;
use shadcn_dioxus::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

#[component]
pub fn BreadcrumbSeparatorDemo() -> Element {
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
                    BreadcrumbLink { href: "#components", "Components" }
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

use dioxus::prelude::*;
use shadcn_dioxus::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

#[component]
pub fn BreadcrumbLinkDemo() -> Element {
    rsx! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                a { href: "#home", ..attrs, "Home" }
                            }
                        }),
                    }
                }
                BreadcrumbSeparator {}
                BreadcrumbItem {
                    BreadcrumbLink {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                a { href: "#components", ..attrs, "Components" }
                            }
                        }),
                    }
                }
                BreadcrumbSeparator {}
                BreadcrumbItem {
                    BreadcrumbPage { "Breadcrumb" }
                }
            }
        }
    }
}

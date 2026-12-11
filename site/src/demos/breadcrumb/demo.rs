use dioxus::prelude::*;
use shadcn_dioxus::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator, Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuAlign,
    DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger,
};

#[component]
pub fn BreadcrumbDemo() -> Element {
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
                    DropdownMenu {
                        DropdownMenuTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        size: ButtonSize::IconSm,
                                        variant: ButtonVariant::Ghost,
                                        attributes: attrs,
                                        BreadcrumbEllipsis {}
                                        span { class: "sr-only", "Toggle menu" }
                                    }
                                }
                            }),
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

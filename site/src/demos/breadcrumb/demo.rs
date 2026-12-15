use dioxus::prelude::*;
use shadcn_dioxus::{
    Breadcrumb, Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuAlign,
};

#[component]
pub fn BreadcrumbDemo() -> Element {
    rsx! {
        Breadcrumb::Root {
            Breadcrumb::List {
                Breadcrumb::Item {
                    Breadcrumb::Link {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                a { href: "#home", ..attrs, "Home" }
                            }
                        }),
                    }
                }
                Breadcrumb::Separator {}
                Breadcrumb::Item {
                    DropdownMenu::Root {
                        DropdownMenu::Trigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        size: ButtonSize::IconSm,
                                        variant: ButtonVariant::Ghost,
                                        attributes: attrs,
                                        Breadcrumb::Ellipsis {}
                                        span { class: "sr-only", "Toggle menu" }
                                    }
                                }
                            }),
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
                Breadcrumb::Separator {}
                Breadcrumb::Item {
                    Breadcrumb::Link {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                a { href: "#components", ..attrs, "Components" }
                            }
                        }),
                    }
                }
                Breadcrumb::Separator {}
                Breadcrumb::Item {
                    Breadcrumb::Page { "Breadcrumb" }
                }
            }
        }
    }
}

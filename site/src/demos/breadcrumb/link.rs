use dioxus::prelude::*;
use shadcn_dioxus::Breadcrumb;

#[component]
pub fn BreadcrumbLinkDemo() -> Element {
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

use dioxus::prelude::*;
use shadcn_dioxus::Breadcrumb;

#[component]
pub fn BreadcrumbEllipsisDemo() -> Element {
    rsx! {
        Breadcrumb::Root {
            Breadcrumb::List {
                Breadcrumb::Item {
                    Breadcrumb::Link { href: "#home", "Home" }
                }
                Breadcrumb::Separator {}
                Breadcrumb::Item {
                    Breadcrumb::Ellipsis {}
                }
                Breadcrumb::Separator {}
                Breadcrumb::Item {
                    Breadcrumb::Link { href: "#components", "Components" }
                }
                Breadcrumb::Separator {}
                Breadcrumb::Item {
                    Breadcrumb::Page { "Breadcrumb" }
                }
            }
        }
    }
}

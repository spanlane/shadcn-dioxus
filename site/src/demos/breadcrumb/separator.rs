use dioxus::prelude::*;
use dioxus_icons::lucide::Dot;
use shadcn_dioxus::Breadcrumb;

#[component]
pub fn BreadcrumbSeparatorDemo() -> Element {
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
                    Breadcrumb::Link { href: "#components", "Components" }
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

use dioxus::prelude::*;
use dioxus_icons::lucide::{AppWindow, Code};
use shadcn_dioxus::Tabs;

#[component]
pub fn TabsIcons() -> Element {
    rsx! {
        Tabs::Root {
            default_value: "preview",
            Tabs::List {
                Tabs::Trigger {
                    value: "preview",
                    AppWindow { class: "size-4", "aria-hidden": "true" }
                    "Preview"
                }
                Tabs::Trigger {
                    value: "code",
                    Code { class: "size-4", "aria-hidden": "true" }
                    "Code"
                }
            }
        }
    }
}

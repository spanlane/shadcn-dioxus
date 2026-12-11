use dioxus::prelude::*;
use dioxus_icons::lucide::{AppWindow, Code};
use shadcn_dioxus::{Tabs, TabsList, TabsTrigger};

#[component]
pub fn TabsIcons() -> Element {
    rsx! {
        Tabs {
            default_value: "preview",
            TabsList {
                TabsTrigger {
                    value: "preview",
                    AppWindow { class: "size-4", "aria-hidden": "true" }
                    "Preview"
                }
                TabsTrigger {
                    value: "code",
                    Code { class: "size-4", "aria-hidden": "true" }
                    "Code"
                }
            }
        }
    }
}

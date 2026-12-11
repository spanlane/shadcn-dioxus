use dioxus::prelude::*;
use shadcn_dioxus::{Tabs, TabsList, TabsTrigger};

#[component]
pub fn TabsDisabled() -> Element {
    rsx! {
        Tabs {
            default_value: "home",
            TabsList {
                TabsTrigger { value: "home", "Home" }
                TabsTrigger { value: "settings", disabled: true, "Disabled" }
            }
        }
    }
}

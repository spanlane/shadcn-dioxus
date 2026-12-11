use dioxus::prelude::*;
use shadcn_dioxus::{Tabs, TabsList, TabsOrientation, TabsTrigger};

#[component]
pub fn TabsVertical() -> Element {
    rsx! {
        Tabs {
            default_value: "account",
            orientation: TabsOrientation::Vertical,
            TabsList {
                TabsTrigger { value: "account", "Account" }
                TabsTrigger { value: "password", "Password" }
                TabsTrigger { value: "notifications", "Notifications" }
            }
        }
    }
}

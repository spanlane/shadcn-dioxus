use dioxus::prelude::*;
use shadcn_dioxus::{Tabs, TabsOrientation};

#[component]
pub fn TabsVertical() -> Element {
    rsx! {
        Tabs::Root {
            default_value: "account",
            orientation: TabsOrientation::Vertical,
            Tabs::List {
                Tabs::Trigger { value: "account", "Account" }
                Tabs::Trigger { value: "password", "Password" }
                Tabs::Trigger { value: "notifications", "Notifications" }
            }
        }
    }
}

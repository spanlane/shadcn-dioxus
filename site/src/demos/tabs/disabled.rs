use dioxus::prelude::*;
use shadcn_dioxus::Tabs;

#[component]
pub fn TabsDisabled() -> Element {
    rsx! {
        Tabs::Root {
            default_value: "home",
            Tabs::List {
                Tabs::Trigger { value: "home", "Home" }
                Tabs::Trigger { value: "settings", disabled: true, "Disabled" }
            }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{Tabs, TabsListVariant};

#[component]
pub fn TabsLine() -> Element {
    rsx! {
        Tabs::Root {
            default_value: "overview",
            Tabs::List {
                variant: TabsListVariant::Line,
                Tabs::Trigger { value: "overview", "Overview" }
                Tabs::Trigger { value: "analytics", "Analytics" }
                Tabs::Trigger { value: "reports", "Reports" }
            }
        }
    }
}

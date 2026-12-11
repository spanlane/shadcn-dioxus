use dioxus::prelude::*;
use shadcn_dioxus::{Tabs, TabsList, TabsListVariant, TabsTrigger};

#[component]
pub fn TabsLine() -> Element {
    rsx! {
        Tabs {
            default_value: "overview",
            TabsList {
                variant: TabsListVariant::Line,
                TabsTrigger { value: "overview", "Overview" }
                TabsTrigger { value: "analytics", "Analytics" }
                TabsTrigger { value: "reports", "Reports" }
            }
        }
    }
}

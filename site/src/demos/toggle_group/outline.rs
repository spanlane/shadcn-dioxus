use dioxus::prelude::*;
use shadcn_dioxus::{ToggleGroup, ToggleGroupItem, ToggleGroupMode, ToggleVariant};

#[component]
pub fn ToggleGroupOutline() -> Element {
    rsx! {
        ToggleGroup {
            r#type: ToggleGroupMode::Single,
            variant: Some(ToggleVariant::Outline),
            default_value: "all",
            ToggleGroupItem {
                value: "all",
                "aria-label": "Toggle all",
                "All"
            }
            ToggleGroupItem {
                value: "missed",
                "aria-label": "Toggle missed",
                "Missed"
            }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{ToggleGroup, ToggleGroupMode, ToggleVariant};

#[component]
pub fn ToggleGroupOutline() -> Element {
    rsx! {
        ToggleGroup::Root {
            r#type: ToggleGroupMode::Single,
            variant: Some(ToggleVariant::Outline),
            default_value: "all",
            ToggleGroup::Item {
                value: "all",
                "aria-label": "Toggle all",
                "All"
            }
            ToggleGroup::Item {
                value: "missed",
                "aria-label": "Toggle missed",
                "Missed"
            }
        }
    }
}

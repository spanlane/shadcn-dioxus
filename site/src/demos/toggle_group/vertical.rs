use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Underline};
use shadcn_dioxus::{
    ToggleGroup, ToggleGroupItem, ToggleGroupMode, ToggleGroupOrientation,
};

#[component]
pub fn ToggleGroupVertical() -> Element {
    rsx! {
        ToggleGroup {
            r#type: ToggleGroupMode::Multiple,
            orientation: ToggleGroupOrientation::Vertical,
            spacing: 1,
            default_values: Some(vec!["bold".to_string(), "italic".to_string()]),
            ToggleGroupItem {
                value: "bold",
                "aria-label": "Toggle bold",
                Bold {}
            }
            ToggleGroupItem {
                value: "italic",
                "aria-label": "Toggle italic",
                Italic {}
            }
            ToggleGroupItem {
                value: "underline",
                "aria-label": "Toggle underline",
                Underline {}
            }
        }
    }
}

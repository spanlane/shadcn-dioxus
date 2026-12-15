use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Underline};
use shadcn_dioxus::{ToggleGroup, ToggleGroupMode, ToggleGroupOrientation};

#[component]
pub fn ToggleGroupVertical() -> Element {
    rsx! {
        ToggleGroup::Root {
            r#type: ToggleGroupMode::Multiple,
            orientation: ToggleGroupOrientation::Vertical,
            spacing: 1,
            default_values: Some(vec!["bold".to_string(), "italic".to_string()]),
            ToggleGroup::Item {
                value: "bold",
                "aria-label": "Toggle bold",
                Bold {}
            }
            ToggleGroup::Item {
                value: "italic",
                "aria-label": "Toggle italic",
                Italic {}
            }
            ToggleGroup::Item {
                value: "underline",
                "aria-label": "Toggle underline",
                Underline {}
            }
        }
    }
}

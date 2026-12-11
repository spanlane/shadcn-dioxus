use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Underline};
use shadcn_dioxus::{ToggleGroup, ToggleGroupItem, ToggleGroupMode};

#[component]
pub fn ToggleGroupDisabled() -> Element {
    rsx! {
        ToggleGroup {
            r#type: ToggleGroupMode::Multiple,
            disabled: true,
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

use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Underline};
use shadcn_dioxus::{ToggleGroup, ToggleGroupItem, ToggleGroupMode, ToggleVariant};

#[component]
pub fn ToggleGroupDemo() -> Element {
    rsx! {
        ToggleGroup {
            r#type: ToggleGroupMode::Multiple,
            variant: Some(ToggleVariant::Outline),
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

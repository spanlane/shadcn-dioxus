use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Underline};
use shadcn_dioxus::{ToggleGroup, ToggleGroupMode, ToggleVariant};

#[component]
pub fn ToggleGroupDemo() -> Element {
    rsx! {
        ToggleGroup::Root {
            r#type: ToggleGroupMode::Multiple,
            variant: Some(ToggleVariant::Outline),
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

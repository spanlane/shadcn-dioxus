use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldContent, FieldDescription, FieldLabel, FieldOrientation, Switch};

#[component]
pub fn SwitchDescription() -> Element {
    rsx! {
        Field {
            orientation: FieldOrientation::Horizontal,
            has_content: true,
            class: "max-w-sm",
            FieldContent {
                FieldLabel { r#for: "switch-focus-mode", "Share across devices" }
                FieldDescription {
                    "Focus is shared across devices, and turns off when you leave the app."
                }
            }
            Switch { id: "switch-focus-mode" }
        }
    }
}

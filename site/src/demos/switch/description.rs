use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldOrientation, Switch};

#[component]
pub fn SwitchDescription() -> Element {
    rsx! {
        Field::Root {
            orientation: FieldOrientation::Horizontal,
            has_content: true,
            class: "max-w-sm",
            Field::Content {
                Field::Label { r#for: "switch-focus-mode", "Share across devices" }
                Field::Description {
                    "Focus is shared across devices, and turns off when you leave the app."
                }
            }
            Switch { id: "switch-focus-mode" }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldContent, FieldDescription, FieldLabel, FieldOrientation, Switch};

#[component]
pub fn SwitchInvalid() -> Element {
    rsx! {
        Field {
            orientation: FieldOrientation::Horizontal,
            has_content: true,
            invalid: true,
            class: "max-w-sm",
            FieldContent {
                FieldLabel { r#for: "switch-terms", "Accept terms and conditions" }
                FieldDescription {
                    "You must accept the terms and conditions to continue."
                }
            }
            Switch { id: "switch-terms", invalid: Some(true) }
        }
    }
}

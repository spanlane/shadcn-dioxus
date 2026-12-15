use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldOrientation, Switch};

#[component]
pub fn SwitchInvalid() -> Element {
    rsx! {
        Field::Root {
            orientation: FieldOrientation::Horizontal,
            has_content: true,
            invalid: true,
            class: "max-w-sm",
            Field::Content {
                Field::Label { r#for: "switch-terms", "Accept terms and conditions" }
                Field::Description {
                    "You must accept the terms and conditions to continue."
                }
            }
            Switch { id: "switch-terms", invalid: Some(true) }
        }
    }
}

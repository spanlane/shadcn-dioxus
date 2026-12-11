use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldLabel, Input};

#[component]
pub fn InputDisabled() -> Element {
    rsx! {
        Field {
            class: "w-full max-w-xs",
            disabled: true,
            FieldLabel { r#for: "input-demo-disabled", "Email" }
            Input {
                id: "input-demo-disabled",
                r#type: "email",
                placeholder: "Email",
                disabled: true,
            }
            FieldDescription { "This field is currently disabled." }
        }
    }
}

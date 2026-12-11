use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldLabel, Input};

#[component]
pub fn InputInvalid() -> Element {
    rsx! {
        Field {
            class: "w-full max-w-xs",
            invalid: true,
            FieldLabel { r#for: "input-invalid", "Invalid Input" }
            Input {
                id: "input-invalid",
                placeholder: "Error",
                "aria-invalid": "true",
            }
            FieldDescription { "This field contains validation errors." }
        }
    }
}

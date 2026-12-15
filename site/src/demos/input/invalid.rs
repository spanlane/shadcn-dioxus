use dioxus::prelude::*;
use shadcn_dioxus::{Field, Input};

#[component]
pub fn InputInvalid() -> Element {
    rsx! {
        Field::Root {
            invalid: true,
            Field::Label { r#for: "input-invalid", "Invalid Input" }
            Input {
                id: "input-invalid",
                placeholder: "Error",
                "aria-invalid": "true",
            }
            Field::Description { "This field contains validation errors." }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldLabel, Input};

#[component]
pub fn InputRequired() -> Element {
    rsx! {
        Field {
            class: "w-full max-w-xs",
            required: true,
            FieldLabel {
                r#for: "input-required",
                "Required Field "
                span { class: "text-destructive", "*" }
            }
            Input {
                id: "input-required",
                placeholder: "This field is required",
                required: true,
            }
            FieldDescription { "This field must be filled out." }
        }
    }
}

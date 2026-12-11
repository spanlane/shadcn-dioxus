use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldLabel, Textarea};

#[component]
pub fn TextareaInvalid() -> Element {
    rsx! {
        Field {
            invalid: true,
            FieldLabel {
                r#for: "textarea-invalid",
                "Message"
            }
            Textarea {
                id: "textarea-invalid",
                rows: Some(4),
                placeholder: "Type your message here.",
                "aria-invalid": "true",
            }
            FieldDescription {
                "Please enter a valid message."
            }
        }
    }
}

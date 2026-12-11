use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldLabel, Textarea};

#[component]
pub fn TextareaField() -> Element {
    rsx! {
        Field {
            FieldLabel {
                r#for: "textarea-message",
                "Message"
            }
            FieldDescription {
                "Enter your message below."
            }
            Textarea {
                id: "textarea-message",
                rows: Some(4),
                placeholder: "Type your message here.",
            }
        }
    }
}

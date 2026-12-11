use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLabel, Textarea};

#[component]
pub fn TextareaDisabled() -> Element {
    rsx! {
        Field {
            disabled: true,
            FieldLabel {
                r#for: "textarea-disabled",
                "Message"
            }
            Textarea {
                id: "textarea-disabled",
                rows: Some(4),
                placeholder: "Type your message here.",
                disabled: true,
            }
        }
    }
}

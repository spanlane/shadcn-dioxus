use dioxus::prelude::*;
use shadcn_dioxus::{Field, Textarea};

#[component]
pub fn TextareaInvalid() -> Element {
    rsx! {
        Field::Root {
            invalid: true,
            Field::Label {
                r#for: "textarea-invalid",
                "Message"
            }
            Textarea {
                id: "textarea-invalid",
                rows: Some(4),
                placeholder: "Type your message here.",
                "aria-invalid": "true",
            }
            Field::Description {
                "Please enter a valid message."
            }
        }
    }
}

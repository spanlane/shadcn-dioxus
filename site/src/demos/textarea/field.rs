use dioxus::prelude::*;
use shadcn_dioxus::{Field, Textarea};

#[component]
pub fn TextareaField() -> Element {
    rsx! {
        Field::Root {
            Field::Label {
                r#for: "textarea-message",
                "Message"
            }
            Field::Description {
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

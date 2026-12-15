use dioxus::prelude::*;
use shadcn_dioxus::{Field, Textarea};

#[component]
pub fn TextareaDisabled() -> Element {
    rsx! {
        Field::Root {
            disabled: true,
            Field::Label {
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

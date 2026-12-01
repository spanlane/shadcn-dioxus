use dioxus::prelude::*;
use shadcn_dioxus::{Label, Textarea};

#[component]
pub fn TextareaDemo() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-md gap-4",
            div {
                class: "grid gap-1.5",
                Label {
                    r#for: "demo-message",
                    "Your message"
                }
                Textarea {
                    id: "demo-message",
                    rows: Some(4),
                    placeholder: "Type your message here.",
                }
            }
            Textarea {
                rows: Some(2),
                placeholder: "Disabled textarea",
                disabled: true,
            }
        }
    }
}

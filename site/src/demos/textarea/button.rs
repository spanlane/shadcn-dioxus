use dioxus::prelude::*;
use shadcn_dioxus::{Button, Textarea};

#[component]
pub fn TextareaButton() -> Element {
    rsx! {
        div {
            class: "grid w-full gap-2",
            Textarea {
                rows: Some(4),
                placeholder: "Type your message here.",
            }
            Button {
                "Send message"
            }
        }
    }
}

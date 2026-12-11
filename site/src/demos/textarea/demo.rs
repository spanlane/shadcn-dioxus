use dioxus::prelude::*;
use shadcn_dioxus::Textarea;

#[component]
pub fn TextareaDemo() -> Element {
    rsx! {
        Textarea {
            rows: Some(4),
            placeholder: "Type your message here.",
        }
    }
}

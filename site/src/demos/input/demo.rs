use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldLabel, Input};

#[component]
pub fn InputDemo() -> Element {
    rsx! {
        Field {
            class: "w-full max-w-xs",
            FieldLabel { r#for: "input-demo-api-key", "API Key" }
            Input {
                id: "input-demo-api-key",
                r#type: "password",
                placeholder: "sk-...",
            }
            FieldDescription { "Your API key is encrypted and stored securely." }
        }
    }
}

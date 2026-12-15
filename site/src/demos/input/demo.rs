use dioxus::prelude::*;
use shadcn_dioxus::{Field, Input};

#[component]
pub fn InputDemo() -> Element {
    rsx! {
        Field::Root {
            Field::Label { r#for: "input-demo-api-key", "API Key" }
            Input {
                id: "input-demo-api-key",
                r#type: "password",
                placeholder: "sk-...",
            }
            Field::Description { "Your API key is encrypted and stored securely." }
        }
    }
}

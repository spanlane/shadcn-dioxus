use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldLabel, Input};

#[component]
pub fn InputField() -> Element {
    rsx! {
        Field {
            class: "w-full max-w-xs",
            FieldLabel { r#for: "input-field-username", "Username" }
            Input {
                id: "input-field-username",
                r#type: "text",
                placeholder: "Enter your username",
            }
            FieldDescription { "Choose a unique username for your account." }
        }
    }
}

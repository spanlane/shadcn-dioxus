use dioxus::prelude::*;
use shadcn_dioxus::{Field, Input};

#[component]
pub fn InputField() -> Element {
    rsx! {
        Field::Root {
            Field::Label { r#for: "input-field-username", "Username" }
            Input {
                id: "input-field-username",
                r#type: "text",
                placeholder: "Enter your username",
            }
            Field::Description { "Choose a unique username for your account." }
        }
    }
}

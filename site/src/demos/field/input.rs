use dioxus::prelude::*;
use shadcn_dioxus::{Field, Input};

#[component]
pub fn FieldInput() -> Element {
    rsx! {
        Field::Set {
            class: "w-full max-w-xs",
            Field::Group {
                Field::Root {
                    Field::Label { r#for: "field-username", "Username" }
                    Input {
                        id: "field-username",
                        r#type: "text",
                        placeholder: "Max Leiter",
                    }
                    Field::Description { "Choose a unique username for your account." }
                }
                Field::Root {
                    Field::Label { r#for: "field-password", "Password" }
                    Field::Description { "Must be at least 8 characters long." }
                    Input {
                        id: "field-password",
                        r#type: "password",
                        placeholder: "••••••••",
                    }
                }
            }
        }
    }
}

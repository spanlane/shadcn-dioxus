use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldGroup, FieldLabel, FieldSet, Input};

#[component]
pub fn FieldInput() -> Element {
    rsx! {
        FieldSet {
            class: "w-full max-w-xs",
            FieldGroup {
                Field {
                    FieldLabel { r#for: "field-username", "Username" }
                    Input {
                        id: "field-username",
                        r#type: "text",
                        placeholder: "Max Leiter",
                    }
                    FieldDescription { "Choose a unique username for your account." }
                }
                Field {
                    FieldLabel { r#for: "field-password", "Password" }
                    FieldDescription { "Must be at least 8 characters long." }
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

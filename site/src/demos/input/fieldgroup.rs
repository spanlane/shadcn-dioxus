use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Field, FieldDescription, FieldGroup, FieldLabel,
    FieldOrientation, Input,
};

#[component]
pub fn InputFieldgroup() -> Element {
    rsx! {
        FieldGroup {
            class: "w-full max-w-xs",
            Field {
                FieldLabel { r#for: "fieldgroup-name", "Name" }
                Input {
                    id: "fieldgroup-name",
                    placeholder: "Jordan Lee",
                }
            }
            Field {
                FieldLabel { r#for: "fieldgroup-email", "Email" }
                Input {
                    id: "fieldgroup-email",
                    r#type: "email",
                    placeholder: "name@example.com",
                }
                FieldDescription { "We'll send updates to this address." }
            }
            Field {
                orientation: FieldOrientation::Horizontal,
                Button {
                    r#type: ButtonType::Reset,
                    variant: ButtonVariant::Outline,
                    "Reset"
                }
                Button {
                    r#type: ButtonType::Submit,
                    "Submit"
                }
            }
        }
    }
}

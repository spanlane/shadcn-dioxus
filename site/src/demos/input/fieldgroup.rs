use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonType, ButtonVariant, Field, FieldOrientation, Input};

#[component]
pub fn InputFieldgroup() -> Element {
    rsx! {
        Field::Group {
            Field::Root {
                Field::Label { r#for: "fieldgroup-name", "Name" }
                Input {
                    id: "fieldgroup-name",
                    placeholder: "Jordan Lee",
                }
            }
            Field::Root {
                Field::Label { r#for: "fieldgroup-email", "Email" }
                Input {
                    id: "fieldgroup-email",
                    r#type: "email",
                    placeholder: "name@example.com",
                }
                Field::Description { "We'll send updates to this address." }
            }
            Field::Root {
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

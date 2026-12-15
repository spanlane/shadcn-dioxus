use dioxus::prelude::*;
use shadcn_dioxus::{Field, Input};

#[component]
pub fn InputDisabled() -> Element {
    rsx! {
        Field::Root {
            disabled: true,
            Field::Label { r#for: "input-demo-disabled", "Email" }
            Input {
                id: "input-demo-disabled",
                r#type: "email",
                placeholder: "Email",
                disabled: true,
            }
            Field::Description { "This field is currently disabled." }
        }
    }
}

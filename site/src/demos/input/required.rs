use dioxus::prelude::*;
use shadcn_dioxus::{Field, Input};

#[component]
pub fn InputRequired() -> Element {
    rsx! {
        Field::Root {
            required: true,
            Field::Label {
                r#for: "input-required",
                "Required Field "
                span { class: "text-destructive", "*" }
            }
            Input {
                id: "input-required",
                placeholder: "This field is required",
                required: true,
            }
            Field::Description { "This field must be filled out." }
        }
    }
}

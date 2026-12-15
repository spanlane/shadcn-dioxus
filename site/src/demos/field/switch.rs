use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldOrientation, Switch};

#[component]
pub fn FieldSwitch() -> Element {
    rsx! {
        Field::Root {
            orientation: FieldOrientation::Horizontal,
            class: "w-fit",
            Field::Label { r#for: "field-2fa", "Multi-factor authentication" }
            Switch { id: "field-2fa" }
        }
    }
}

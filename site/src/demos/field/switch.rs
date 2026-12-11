use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLabel, FieldOrientation, Switch};

#[component]
pub fn FieldSwitch() -> Element {
    rsx! {
        Field {
            orientation: FieldOrientation::Horizontal,
            class: "w-fit",
            FieldLabel { r#for: "field-2fa", "Multi-factor authentication" }
            Switch { id: "field-2fa" }
        }
    }
}

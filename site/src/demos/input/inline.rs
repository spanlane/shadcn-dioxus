use dioxus::prelude::*;
use shadcn_dioxus::{Button, Field, FieldOrientation, Input};

#[component]
pub fn InputInline() -> Element {
    rsx! {
        Field::Root {
            orientation: FieldOrientation::Horizontal,
            Input { r#type: "search", placeholder: "Search..." }
            Button { "Search" }
        }
    }
}

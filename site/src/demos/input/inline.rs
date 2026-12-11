use dioxus::prelude::*;
use shadcn_dioxus::{Button, Field, FieldOrientation, Input};

#[component]
pub fn InputInline() -> Element {
    rsx! {
        Field {
            orientation: FieldOrientation::Horizontal,
            class: "w-full max-w-xs",
            Input { r#type: "search", placeholder: "Search..." }
            Button { "Search" }
        }
    }
}

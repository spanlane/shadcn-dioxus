use dioxus::prelude::*;
use shadcn_dioxus::{Field, Input};

#[component]
pub fn InputGrid() -> Element {
    rsx! {
        Field::Group {
            class: "grid w-full max-w-sm grid-cols-2",
            Field::Root {
                Field::Label { r#for: "input-first-name", "First Name" }
                Input { id: "input-first-name", placeholder: "Jordan" }
            }
            Field::Root {
                Field::Label { r#for: "input-last-name", "Last Name" }
                Input { id: "input-last-name", placeholder: "Lee" }
            }
        }
    }
}

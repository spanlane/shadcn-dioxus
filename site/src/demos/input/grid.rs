use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldGroup, FieldLabel, Input};

#[component]
pub fn InputGrid() -> Element {
    rsx! {
        FieldGroup {
            class: "grid w-full max-w-sm grid-cols-2",
            Field {
                FieldLabel { r#for: "input-first-name", "First Name" }
                Input { id: "input-first-name", placeholder: "Jordan" }
            }
            Field {
                FieldLabel { r#for: "input-last-name", "Last Name" }
                Input { id: "input-last-name", placeholder: "Lee" }
            }
        }
    }
}

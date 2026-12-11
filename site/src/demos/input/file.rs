use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldLabel, Input};

#[component]
pub fn InputFile() -> Element {
    rsx! {
        Field {
            class: "w-full max-w-xs",
            FieldLabel { r#for: "input-picture", "Picture" }
            Input {
                id: "input-picture",
                r#type: "file",
            }
            FieldDescription { "Select a picture to upload." }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{Field, Input};

#[component]
pub fn InputFile() -> Element {
    rsx! {
        Field::Root {
            Field::Label { r#for: "input-picture", "Picture" }
            Input {
                id: "input-picture",
                r#type: "file",
            }
            Field::Description { "Select a picture to upload." }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLabel, Progress};

#[component]
pub fn ProgressWithLabel() -> Element {
    rsx! {
        Field { class: "w-full max-w-sm",
            FieldLabel { r#for: "progress-upload",
                span { "Upload progress" }
                span { class: "ms-auto", "66%" }
            }
            Progress {
                value: Some(66.0),
                id: "progress-upload",
            }
        }
    }
}

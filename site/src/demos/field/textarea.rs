use dioxus::prelude::*;
use shadcn_dioxus::{Field, Textarea};

#[component]
pub fn FieldTextarea() -> Element {
    rsx! {
        Field::Set {
            class: "w-full max-w-xs",
            Field::Group {
                Field::Root {
                    Field::Label { r#for: "field-feedback", "Feedback" }
                    Textarea {
                        id: "field-feedback",
                        placeholder: "Your feedback helps us improve...",
                        rows: 4,
                    }
                    Field::Description { "Share your thoughts about our service." }
                }
            }
        }
    }
}

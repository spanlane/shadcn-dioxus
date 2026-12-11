use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldGroup, FieldLabel, FieldSet, Textarea};

#[component]
pub fn FieldTextarea() -> Element {
    rsx! {
        FieldSet {
            class: "w-full max-w-xs",
            FieldGroup {
                Field {
                    FieldLabel { r#for: "field-feedback", "Feedback" }
                    Textarea {
                        id: "field-feedback",
                        placeholder: "Your feedback helps us improve...",
                        rows: 4,
                    }
                    FieldDescription { "Share your thoughts about our service." }
                }
            }
        }
    }
}

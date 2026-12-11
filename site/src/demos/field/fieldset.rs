use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet, Input,
};

#[component]
pub fn FieldFieldset() -> Element {
    rsx! {
        FieldSet {
            class: "w-full max-w-sm",
            FieldLegend { "Address Information" }
            FieldDescription { "We need your address to deliver your order." }
            FieldGroup {
                Field {
                    FieldLabel { r#for: "field-street", "Street Address" }
                    Input {
                        id: "field-street",
                        r#type: "text",
                        placeholder: "123 Main St",
                    }
                }
                div {
                    class: "grid grid-cols-2 gap-4",
                    Field {
                        FieldLabel { r#for: "field-city", "City" }
                        Input {
                            id: "field-city",
                            r#type: "text",
                            placeholder: "New York",
                        }
                    }
                    Field {
                        FieldLabel { r#for: "field-zip", "Postal Code" }
                        Input {
                            id: "field-zip",
                            r#type: "text",
                            placeholder: "90502",
                        }
                    }
                }
            }
        }
    }
}

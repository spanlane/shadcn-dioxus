use dioxus::prelude::*;
use shadcn_dioxus::{Field, Input};

#[component]
pub fn FieldFieldset() -> Element {
    rsx! {
        Field::Set {
            class: "w-full max-w-sm",
            Field::Legend { "Address Information" }
            Field::Description { "We need your address to deliver your order." }
            Field::Group {
                Field::Root {
                    Field::Label { r#for: "field-street", "Street Address" }
                    Input {
                        id: "field-street",
                        r#type: "text",
                        placeholder: "123 Main St",
                    }
                }
                div {
                    class: "grid grid-cols-2 gap-4",
                    Field::Root {
                        Field::Label { r#for: "field-city", "City" }
                        Input {
                            id: "field-city",
                            r#type: "text",
                            placeholder: "New York",
                        }
                    }
                    Field::Root {
                        Field::Label { r#for: "field-zip", "Postal Code" }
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

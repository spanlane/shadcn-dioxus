use dioxus::prelude::*;
use shadcn_dioxus::{Field, Select};

#[component]
pub fn SelectInvalid() -> Element {
    rsx! {
        Field::Root { invalid: true, class: "w-full max-w-48",
            Field::Label { "Fruit" }
            Select::Root { invalid: Some(true),
                Select::Trigger { invalid: Some(true),
                    Select::Value { placeholder: "Select a fruit" }
                }
                Select::Content {
                    Select::Group {
                        Select::Item { value: "apple", "Apple" }
                        Select::Item { value: "banana", "Banana" }
                        Select::Item { value: "blueberry", "Blueberry" }
                    }
                }
            }
            Field::Error { "Please select a fruit." }
        }
    }
}

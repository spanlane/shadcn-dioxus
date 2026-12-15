use dioxus::prelude::*;
use shadcn_dioxus::Select;

#[component]
pub fn SelectDemo() -> Element {
    rsx! {
        Select::Root {
            Select::Trigger { class: "w-full max-w-48",
                Select::Value { placeholder: "Select a fruit" }
            }
            Select::Content {
                Select::Group {
                    Select::Label { "Fruits" }
                    Select::Item { value: "apple", "Apple" }
                    Select::Item { value: "banana", "Banana" }
                    Select::Item { value: "blueberry", "Blueberry" }
                    Select::Item { value: "grapes", "Grapes" }
                    Select::Item { value: "pineapple", "Pineapple" }
                }
            }
        }
    }
}

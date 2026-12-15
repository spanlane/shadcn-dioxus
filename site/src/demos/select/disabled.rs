use dioxus::prelude::*;
use shadcn_dioxus::Select;

#[component]
pub fn SelectDisabled() -> Element {
    rsx! {
        Select::Root { disabled: true,
            Select::Trigger { class: "w-full max-w-48",
                Select::Value { placeholder: "Select a fruit" }
            }
            Select::Content {
                Select::Group {
                    Select::Item { value: "apple", "Apple" }
                    Select::Item { value: "banana", "Banana" }
                    Select::Item { value: "blueberry", "Blueberry" }
                    Select::Item { value: "grapes", disabled: true, "Grapes" }
                    Select::Item { value: "pineapple", "Pineapple" }
                }
            }
        }
    }
}

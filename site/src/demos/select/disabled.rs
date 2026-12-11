use dioxus::prelude::*;
use shadcn_dioxus::{
    Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue,
};

#[component]
pub fn SelectDisabled() -> Element {
    rsx! {
        Select { disabled: true,
            SelectTrigger { class: "w-full max-w-48",
                SelectValue { placeholder: "Select a fruit" }
            }
            SelectContent {
                SelectGroup {
                    SelectItem { value: "apple", "Apple" }
                    SelectItem { value: "banana", "Banana" }
                    SelectItem { value: "blueberry", "Blueberry" }
                    SelectItem { value: "grapes", disabled: true, "Grapes" }
                    SelectItem { value: "pineapple", "Pineapple" }
                }
            }
        }
    }
}

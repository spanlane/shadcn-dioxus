use dioxus::prelude::*;
use shadcn_dioxus::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue,
};

#[component]
pub fn SelectDemo() -> Element {
    rsx! {
        Select {
            SelectTrigger { class: "w-full max-w-48",
                SelectValue { placeholder: "Select a fruit" }
            }
            SelectContent {
                SelectGroup {
                    SelectLabel { "Fruits" }
                    SelectItem { value: "apple", "Apple" }
                    SelectItem { value: "banana", "Banana" }
                    SelectItem { value: "blueberry", "Blueberry" }
                    SelectItem { value: "grapes", "Grapes" }
                    SelectItem { value: "pineapple", "Pineapple" }
                }
            }
        }
    }
}

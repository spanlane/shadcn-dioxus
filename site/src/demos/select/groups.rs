use dioxus::prelude::*;
use shadcn_dioxus::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectSeparator, SelectTrigger,
    SelectValue,
};

#[component]
pub fn SelectGroups() -> Element {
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
                }
                SelectSeparator {}
                SelectGroup {
                    SelectLabel { "Vegetables" }
                    SelectItem { value: "carrot", "Carrot" }
                    SelectItem { value: "broccoli", "Broccoli" }
                    SelectItem { value: "spinach", "Spinach" }
                }
            }
        }
    }
}

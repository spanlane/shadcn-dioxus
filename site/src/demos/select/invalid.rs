use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldError, FieldLabel, Select, SelectContent, SelectGroup, SelectItem, SelectTrigger,
    SelectValue,
};

#[component]
pub fn SelectInvalid() -> Element {
    rsx! {
        Field { invalid: true, class: "w-full max-w-48",
            FieldLabel { "Fruit" }
            Select { invalid: Some(true),
                SelectTrigger { invalid: Some(true),
                    SelectValue { placeholder: "Select a fruit" }
                }
                SelectContent {
                    SelectGroup {
                        SelectItem { value: "apple", "Apple" }
                        SelectItem { value: "banana", "Banana" }
                        SelectItem { value: "blueberry", "Blueberry" }
                    }
                }
            }
            FieldError { "Please select a fruit." }
        }
    }
}

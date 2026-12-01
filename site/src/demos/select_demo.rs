use dioxus::prelude::*;
use shadcn_dioxus::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectPosition, SelectSeparator,
    SelectTrigger, SelectValue,
};

#[component]
pub fn SelectDemo() -> Element {
    let mut selected = use_signal(|| Some("apple".to_string()));
    let selected_text = selected().unwrap_or_else(|| "none".to_string());

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            Select {
                value: selected(),
                on_value_change: move |val: Option<String>| selected.set(val),
                SelectTrigger {
                    class: "w-[200px]",
                    SelectValue { placeholder: "Select a fruit" }
                }
                SelectContent {
                    position: SelectPosition::Popper,
                    SelectGroup {
                        SelectLabel { "Fruits" }
                        SelectItem { value: "apple", "Apple" }
                        SelectItem { value: "banana", "Banana" }
                        SelectItem { value: "blueberry", "Blueberry" }
                        SelectItem { value: "grapes", "Grapes" }
                        SelectItem { value: "pineapple", "Pineapple" }
                    }
                    SelectSeparator {}
                    SelectGroup {
                        SelectLabel { "Citrus" }
                        SelectItem { value: "orange", "Orange" }
                        SelectItem { value: "lemon", "Lemon" }
                    }
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Selected value: {selected_text}"
            }
        }
    }
}

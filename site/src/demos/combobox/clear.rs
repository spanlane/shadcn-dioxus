use dioxus::prelude::*;
use shadcn_dioxus::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxItemData,
    ComboboxList,
};

const FRAMEWORKS: &[(&str, &str)] = &[
    ("dioxus", "Dioxus"),
    ("leptos", "Leptos"),
    ("yew", "Yew"),
    ("sycamore", "Sycamore"),
    ("tauri", "Tauri"),
];

#[component]
pub fn ComboboxClearDemo() -> Element {
    let items: Vec<ComboboxItemData> = FRAMEWORKS
        .iter()
        .map(|(val, label)| ComboboxItemData::new(*val, *label, false))
        .collect();

    rsx! {
        Combobox {
            items: items,
            default_value: "dioxus",
            ComboboxInput {
                placeholder: "Select a framework",
                show_clear: true,
            }
            ComboboxContent {
                ComboboxEmpty { "No items found." }
                ComboboxList {
                    for (val, label) in FRAMEWORKS {
                        ComboboxItem { key: "{val}", value: *val, label: *label,
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}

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
pub fn ComboboxDisabled() -> Element {
    let items: Vec<ComboboxItemData> = FRAMEWORKS
        .iter()
        .map(|(val, label)| ComboboxItemData::new(*val, *label, false))
        .collect();

    rsx! {
        Combobox {
            items: items,
            disabled: true,
            ComboboxInput {
                placeholder: "Select a framework",
                disabled: true,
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

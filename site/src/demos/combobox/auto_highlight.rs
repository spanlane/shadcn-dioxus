use dioxus::prelude::*;
use shadcn_dioxus::{
    Combobox, ComboboxAutoHighlight, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem,
    ComboboxItemData, ComboboxList,
};

const FRAMEWORKS: &[(&str, &str)] = &[
    ("dioxus", "Dioxus"),
    ("leptos", "Leptos"),
    ("yew", "Yew"),
    ("sycamore", "Sycamore"),
    ("tauri", "Tauri"),
];

#[component]
pub fn ComboboxAutoHighlightDemo() -> Element {
    let items: Vec<ComboboxItemData> = FRAMEWORKS
        .iter()
        .map(|(val, label)| ComboboxItemData::new(*val, *label, false))
        .collect();

    rsx! {
        Combobox {
            items: items,
            auto_highlight: ComboboxAutoHighlight::InputChange,
            ComboboxInput { placeholder: "Select a framework" }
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

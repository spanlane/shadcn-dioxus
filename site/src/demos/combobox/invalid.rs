use dioxus::prelude::*;
use shadcn_dioxus::{Combobox, ComboboxItemData};

const FRAMEWORKS: &[(&str, &str)] = &[
    ("dioxus", "Dioxus"),
    ("leptos", "Leptos"),
    ("yew", "Yew"),
    ("sycamore", "Sycamore"),
    ("tauri", "Tauri"),
];

#[component]
pub fn ComboboxInvalid() -> Element {
    let items: Vec<ComboboxItemData> = FRAMEWORKS
        .iter()
        .map(|(val, label)| ComboboxItemData::new(*val, *label, false))
        .collect();

    rsx! {
        Combobox::Root {
            items: items,
            invalid: Some(true),
            Combobox::Input {
                placeholder: "Select a framework",
                invalid: Some(true),
            }
            Combobox::Content {
                Combobox::Empty { "No items found." }
                Combobox::List {
                    for (val, label) in FRAMEWORKS {
                        Combobox::Item { key: "{val}", value: *val, label: *label,
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}

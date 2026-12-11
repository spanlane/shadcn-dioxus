use dioxus::prelude::*;
use shadcn_dioxus::{
    Combobox, ComboboxAutoHighlight, ComboboxChip, ComboboxChips, ComboboxChipsInput,
    ComboboxContent, ComboboxEmpty, ComboboxItem, ComboboxItemData, ComboboxList, ComboboxMode,
    use_combobox_anchor,
};

const FRAMEWORKS: &[(&str, &str)] = &[
    ("dioxus", "Dioxus"),
    ("leptos", "Leptos"),
    ("yew", "Yew"),
    ("sycamore", "Sycamore"),
    ("tauri", "Tauri"),
];

fn label_for(value: &str) -> &str {
    FRAMEWORKS
        .iter()
        .find_map(|(val, label)| (*val == value).then_some(*label))
        .unwrap_or(value)
}

#[component]
pub fn ComboboxMultiple() -> Element {
    let mut selected = use_signal(|| vec!["dioxus".to_string()]);
    let anchor = use_combobox_anchor();
    let items: Vec<ComboboxItemData> = FRAMEWORKS
        .iter()
        .map(|(val, label)| ComboboxItemData::new(*val, *label, false))
        .collect();

    rsx! {
        Combobox {
            mode: ComboboxMode::Multiple,
            auto_highlight: ComboboxAutoHighlight::InputChange,
            items: items,
            values: Some(selected()),
            on_values_change: move |next: Vec<String>| selected.set(next),
            ComboboxChips {
                anchor: Some(anchor.clone()),
                class: "w-full max-w-xs",
                for val in selected() {
                    ComboboxChip { key: "{val}", value: val.clone(),
                        "{label_for(&val)}"
                    }
                }
                ComboboxChipsInput { placeholder: "Add framework..." }
            }
            ComboboxContent { anchor: Some(anchor),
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

use dioxus::prelude::*;
use shadcn_dioxus::{
    Combobox, ComboboxChip, ComboboxChips, ComboboxChipsInput, ComboboxContent, ComboboxEmpty,
    ComboboxGroup, ComboboxInput, ComboboxItem, ComboboxItemData, ComboboxLabel, ComboboxList,
    ComboboxMode, ComboboxSeparator, use_combobox_anchor,
};

fn framework_label(value: &str) -> &str {
    match value {
        "dioxus" => "Dioxus",
        "leptos" => "Leptos",
        "yew" => "Yew",
        "sycamore" => "Sycamore",
        "tauri" => "Tauri",
        "axum" => "Axum",
        _ => value,
    }
}

#[component]
pub fn ComboboxDemo() -> Element {
    let mut single_value = use_signal(|| Some("dioxus".to_string()));
    let mut multi_values = use_signal(|| vec!["dioxus".to_string(), "tauri".to_string()]);
    let anchor = use_combobox_anchor();

    let single_items = vec![
        ComboboxItemData::new("dioxus", "Dioxus", false),
        ComboboxItemData::new("leptos", "Leptos", false),
        ComboboxItemData::new("yew", "Yew", false),
        ComboboxItemData::new("sycamore", "Sycamore", false),
    ];

    let multi_items = vec![
        ComboboxItemData::new("dioxus", "Dioxus", false),
        ComboboxItemData::new("leptos", "Leptos", false),
        ComboboxItemData::new("tauri", "Tauri", false),
        ComboboxItemData::new("axum", "Axum", false),
    ];

    let single_text = single_value()
        .map(|val| framework_label(&val).to_string())
        .unwrap_or_else(|| "None".to_string());
    let multi_text = {
        let selected = multi_values();
        if selected.is_empty() {
            "None".to_string()
        } else {
            selected
                .iter()
                .map(|val| framework_label(val))
                .collect::<Vec<_>>()
                .join(", ")
        }
    };

    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-6",
            div {
                class: "flex flex-col gap-2",
                p {
                    class: "text-xs font-medium text-muted-foreground",
                    "Single select"
                }
                Combobox {
                    mode: ComboboxMode::Single,
                    default_value: "dioxus",
                    on_value_change: move |next: Option<String>| single_value.set(next),
                    items: single_items,
                    ComboboxInput {
                        class: "w-full",
                        placeholder: "Select a framework...",
                        show_trigger: true,
                        show_clear: true,
                    }
                    ComboboxContent {
                        ComboboxList {
                            ComboboxGroup {
                                ComboboxLabel { "Rust UI" }
                                ComboboxItem { value: "dioxus", label: "Dioxus", "Dioxus" }
                                ComboboxItem { value: "leptos", label: "Leptos", "Leptos" }
                                ComboboxItem { value: "yew", label: "Yew", "Yew" }
                                ComboboxItem { value: "sycamore", label: "Sycamore", "Sycamore" }
                            }
                            ComboboxEmpty { "No framework found." }
                        }
                    }
                }
                p {
                    class: "text-xs text-muted-foreground",
                    "Selected: {single_text}"
                }
            }
            div {
                class: "flex flex-col gap-2",
                p {
                    class: "text-xs font-medium text-muted-foreground",
                    "Multi-select chips"
                }
                Combobox {
                    mode: ComboboxMode::Multiple,
                    values: Some(multi_values()),
                    on_values_change: move |next: Vec<String>| multi_values.set(next),
                    items: multi_items,
                    ComboboxChips {
                        anchor: Some(anchor.clone()),
                        for val in multi_values() {
                            ComboboxChip {
                                key: "{val}",
                                value: val.clone(),
                                "{framework_label(&val)}"
                            }
                        }
                        ComboboxChipsInput {
                            placeholder: "Add stack...",
                        }
                    }
                    ComboboxContent {
                        anchor: Some(anchor),
                        ComboboxList {
                            ComboboxGroup {
                                ComboboxLabel { "Frontend" }
                                ComboboxItem { value: "dioxus", label: "Dioxus", "Dioxus" }
                                ComboboxItem { value: "leptos", label: "Leptos", "Leptos" }
                            }
                            ComboboxSeparator {}
                            ComboboxGroup {
                                ComboboxLabel { "Runtime" }
                                ComboboxItem { value: "tauri", label: "Tauri", "Tauri" }
                                ComboboxItem { value: "axum", label: "Axum", "Axum" }
                            }
                            ComboboxEmpty { "No stack item found." }
                        }
                    }
                }
                p {
                    class: "text-xs text-muted-foreground",
                    "Stack: {multi_text}"
                }
            }
        }
    }
}

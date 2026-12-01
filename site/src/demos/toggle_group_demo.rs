use dioxus::prelude::*;
use shadcn_dioxus::{
    ToggleGroup, ToggleGroupItem, ToggleGroupMode, ToggleSize, ToggleVariant,
};

#[component]
pub fn ToggleGroupDemo() -> Element {
    let mut alignment = use_signal(|| "left".to_string());
    let mut formats = use_signal(|| vec!["bold".to_string()]);

    let active_formats = if formats().is_empty() {
        "none".to_string()
    } else {
        formats().join(", ")
    };

    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            ToggleGroup {
                r#type: ToggleGroupMode::Single,
                variant: Some(ToggleVariant::Outline),
                size: Some(ToggleSize::Sm),
                spacing: 0,
                value: Some(alignment()),
                on_value_change: move |next| alignment.set(next),
                ToggleGroupItem {
                    value: "left",
                    "aria-label": "Align left",
                    "Left"
                }
                ToggleGroupItem {
                    value: "center",
                    "aria-label": "Align center",
                    "Center"
                }
                ToggleGroupItem {
                    value: "right",
                    "aria-label": "Align right",
                    "Right"
                }
            }
            ToggleGroup {
                r#type: ToggleGroupMode::Multiple,
                variant: Some(ToggleVariant::Default),
                size: Some(ToggleSize::Default),
                spacing: 2,
                values: Some(formats()),
                on_values_change: move |next| formats.set(next),
                ToggleGroupItem {
                    value: "bold",
                    "aria-label": "Toggle bold",
                    span { class: "font-bold", "B" }
                }
                ToggleGroupItem {
                    value: "italic",
                    "aria-label": "Toggle italic",
                    span { class: "italic", "I" }
                }
                ToggleGroupItem {
                    value: "underline",
                    "aria-label": "Toggle underline",
                    span { class: "underline", "U" }
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Alignment: {alignment} | Formats: {active_formats}"
            }
        }
    }
}

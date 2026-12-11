use dioxus::prelude::*;
use shadcn_dioxus::{ToggleGroup, ToggleGroupItem, ToggleGroupMode, ToggleVariant};

#[component]
pub fn ToggleGroupSingle() -> Element {
    let mut alignment = use_signal(|| "left".to_string());

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            ToggleGroup {
                r#type: ToggleGroupMode::Single,
                variant: Some(ToggleVariant::Outline),
                value: alignment(),
                on_value_change: move |next: String| {
                    if !next.is_empty() {
                        alignment.set(next);
                    }
                },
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
            p {
                class: "text-xs text-muted-foreground",
                "Selected alignment: {alignment}"
            }
        }
    }
}

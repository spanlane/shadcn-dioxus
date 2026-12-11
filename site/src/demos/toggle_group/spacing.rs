use dioxus::prelude::*;
use shadcn_dioxus::{ToggleGroup, ToggleGroupItem, ToggleGroupMode, ToggleSize, ToggleVariant};

#[component]
pub fn ToggleGroupSpacing() -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-4",
            ToggleGroup {
                r#type: ToggleGroupMode::Single,
                variant: Some(ToggleVariant::Outline),
                size: Some(ToggleSize::Sm),
                spacing: 0,
                default_value: "top",
                ToggleGroupItem { value: "top", "aria-label": "Toggle top", "Top" }
                ToggleGroupItem { value: "bottom", "aria-label": "Toggle bottom", "Bottom" }
                ToggleGroupItem { value: "left", "aria-label": "Toggle left", "Left" }
                ToggleGroupItem { value: "right", "aria-label": "Toggle right", "Right" }
            }
            ToggleGroup {
                r#type: ToggleGroupMode::Single,
                variant: Some(ToggleVariant::Outline),
                size: Some(ToggleSize::Sm),
                spacing: 2,
                default_value: "top",
                ToggleGroupItem { value: "top", "aria-label": "Toggle top", "Top" }
                ToggleGroupItem { value: "bottom", "aria-label": "Toggle bottom", "Bottom" }
                ToggleGroupItem { value: "left", "aria-label": "Toggle left", "Left" }
                ToggleGroupItem { value: "right", "aria-label": "Toggle right", "Right" }
            }
        }
    }
}

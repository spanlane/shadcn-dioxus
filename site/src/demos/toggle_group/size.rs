use dioxus::prelude::*;
use shadcn_dioxus::{ToggleGroup, ToggleGroupMode, ToggleSize, ToggleVariant};

#[component]
pub fn ToggleGroupSize() -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-4",
            ToggleGroup::Root {
                r#type: ToggleGroupMode::Single,
                variant: Some(ToggleVariant::Outline),
                size: Some(ToggleSize::Sm),
                default_value: "top",
                ToggleGroup::Item { value: "top", "aria-label": "Toggle top", "Top" }
                ToggleGroup::Item { value: "bottom", "aria-label": "Toggle bottom", "Bottom" }
                ToggleGroup::Item { value: "left", "aria-label": "Toggle left", "Left" }
                ToggleGroup::Item { value: "right", "aria-label": "Toggle right", "Right" }
            }
            ToggleGroup::Root {
                r#type: ToggleGroupMode::Single,
                variant: Some(ToggleVariant::Outline),
                default_value: "top",
                ToggleGroup::Item { value: "top", "aria-label": "Toggle top", "Top" }
                ToggleGroup::Item { value: "bottom", "aria-label": "Toggle bottom", "Bottom" }
                ToggleGroup::Item { value: "left", "aria-label": "Toggle left", "Left" }
                ToggleGroup::Item { value: "right", "aria-label": "Toggle right", "Right" }
            }
        }
    }
}

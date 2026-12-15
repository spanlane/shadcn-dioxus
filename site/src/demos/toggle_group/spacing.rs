use dioxus::prelude::*;
use shadcn_dioxus::{ToggleGroup, ToggleGroupMode, ToggleSize, ToggleVariant};

#[component]
pub fn ToggleGroupSpacing() -> Element {
    rsx! {
        ToggleGroup::Root {
            r#type: ToggleGroupMode::Single,
            variant: Some(ToggleVariant::Outline),
            size: Some(ToggleSize::Sm),
            spacing: 2,
            default_value: "top",
            ToggleGroup::Item { value: "top", "aria-label": "Toggle top", "Top" }
            ToggleGroup::Item { value: "bottom", "aria-label": "Toggle bottom", "Bottom" }
            ToggleGroup::Item { value: "left", "aria-label": "Toggle left", "Left" }
            ToggleGroup::Item { value: "right", "aria-label": "Toggle right", "Right" }
        }
    }
}

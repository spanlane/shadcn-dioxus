use dioxus::prelude::*;
use dioxus_icons::lucide::{Minus, Plus};
use shadcn_dioxus::{Button, ButtonGroup, ButtonGroupOrientation, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonGroupOrientationDemo() -> Element {
    rsx! {
        ButtonGroup::Root {
            orientation: ButtonGroupOrientation::Vertical,
            "aria-label": "Media controls",
            class: "h-fit",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                "aria-label": "Zoom in",
                Plus { "aria-hidden": "true" }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                "aria-label": "Zoom out",
                Minus { "aria-hidden": "true" }
            }
        }
    }
}

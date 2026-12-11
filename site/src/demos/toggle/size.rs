use dioxus::prelude::*;
use shadcn_dioxus::{Toggle, ToggleSize, ToggleVariant};

#[component]
pub fn ToggleSizeDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap items-center gap-2",
            Toggle {
                variant: ToggleVariant::Outline,
                size: ToggleSize::Sm,
                "aria-label": "Toggle small",
                "Small"
            }
            Toggle {
                variant: ToggleVariant::Outline,
                size: ToggleSize::Default,
                "aria-label": "Toggle default",
                "Default"
            }
            Toggle {
                variant: ToggleVariant::Outline,
                size: ToggleSize::Lg,
                "aria-label": "Toggle large",
                "Large"
            }
        }
    }
}

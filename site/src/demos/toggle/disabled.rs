use dioxus::prelude::*;
use shadcn_dioxus::{Toggle, ToggleVariant};

#[component]
pub fn ToggleDisabled() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap items-center gap-2",
            Toggle {
                disabled: true,
                "aria-label": "Toggle disabled",
                "Disabled"
            }
            Toggle {
                variant: ToggleVariant::Outline,
                disabled: true,
                "aria-label": "Toggle disabled outline",
                "Disabled"
            }
        }
    }
}

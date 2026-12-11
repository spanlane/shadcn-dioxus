use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic};
use shadcn_dioxus::{Toggle, ToggleVariant};

#[component]
pub fn ToggleOutline() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap items-center gap-2",
            Toggle {
                variant: ToggleVariant::Outline,
                "aria-label": "Toggle italic",
                Italic {}
                "Italic"
            }
            Toggle {
                variant: ToggleVariant::Outline,
                "aria-label": "Toggle bold",
                Bold {}
                "Bold"
            }
        }
    }
}

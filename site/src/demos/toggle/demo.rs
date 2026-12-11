use dioxus::prelude::*;
use shadcn_dioxus::icons::Bookmark;
use shadcn_dioxus::{Toggle, ToggleSize, ToggleVariant};

#[component]
pub fn ToggleDemo() -> Element {
    rsx! {
        Toggle {
            variant: ToggleVariant::Outline,
            size: ToggleSize::Sm,
            "aria-label": "Toggle bookmark",
            Bookmark { class: "group-data-[state=on]/toggle:fill-foreground" }
            "Bookmark"
        }
    }
}

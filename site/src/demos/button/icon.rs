use dioxus::prelude::*;
use dioxus_icons::lucide::CircleFadingArrowUp;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonIcon() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Icon,
            "aria-label": "Upgrade",
            CircleFadingArrowUp { "aria-hidden": "true" }
        }
    }
}

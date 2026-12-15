use dioxus::prelude::*;
use dioxus_icons::lucide::ArrowUp;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonRounded() -> Element {
    rsx! {
        div {
            class: "flex gap-2",
            Button {
                class: "rounded-full",
                "Get Started"
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                class: "rounded-full",
                "aria-label": "Scroll to top",
                ArrowUp { "aria-hidden": "true" }
            }
        }
    }
}

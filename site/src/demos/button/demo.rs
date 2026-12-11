use dioxus::prelude::*;
use dioxus_icons::lucide::ArrowUp;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap items-center gap-2 md:flex-row",
            Button {
                variant: ButtonVariant::Outline,
                "Button"
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                "aria-label": "Submit",
                ArrowUp { "aria-hidden": "true" }
            }
        }
    }
}

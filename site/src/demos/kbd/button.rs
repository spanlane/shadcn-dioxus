use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Kbd};

#[component]
pub fn KbdButton() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            "Accept"
            Kbd::Root {
                "data-icon": "inline-end",
                class: "translate-x-0.5",
                "⏎"
            }
        }
    }
}

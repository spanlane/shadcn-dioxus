use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn ButtonOutline() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            "Outline"
        }
    }
}

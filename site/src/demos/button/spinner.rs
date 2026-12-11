use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Spinner};

#[component]
pub fn ButtonSpinner() -> Element {
    rsx! {
        div {
            class: "flex gap-2",
            Button {
                variant: ButtonVariant::Outline,
                disabled: true,
                Spinner { "data-icon": "inline-start" }
                "Generating"
            }
            Button {
                variant: ButtonVariant::Secondary,
                disabled: true,
                "Downloading"
                Spinner { "data-icon": "inline-end" }
            }
        }
    }
}

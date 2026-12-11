use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Spinner};

#[component]
pub fn SpinnerButton() -> Element {
    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            Button {
                disabled: true,
                size: ButtonSize::Sm,
                Spinner { "data-icon": "inline-start" }
                "Loading..."
            }
            Button {
                variant: ButtonVariant::Outline,
                disabled: true,
                size: ButtonSize::Sm,
                Spinner { "data-icon": "inline-start" }
                "Please wait"
            }
            Button {
                variant: ButtonVariant::Secondary,
                disabled: true,
                size: ButtonSize::Sm,
                Spinner { "data-icon": "inline-start" }
                "Processing"
            }
        }
    }
}

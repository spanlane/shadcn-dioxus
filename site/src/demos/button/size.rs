use dioxus::prelude::*;
use dioxus_icons::lucide::ArrowUpRight;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonSizeDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-col items-start gap-8 sm:flex-row",
            div {
                class: "flex items-start gap-2",
                Button {
                    size: ButtonSize::Xs,
                    variant: ButtonVariant::Outline,
                    "Extra Small"
                }
                Button {
                    size: ButtonSize::IconXs,
                    variant: ButtonVariant::Outline,
                    "aria-label": "Submit",
                    ArrowUpRight { "aria-hidden": "true" }
                }
            }
            div {
                class: "flex items-start gap-2",
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    "Small"
                }
                Button {
                    size: ButtonSize::IconSm,
                    variant: ButtonVariant::Outline,
                    "aria-label": "Submit",
                    ArrowUpRight { "aria-hidden": "true" }
                }
            }
            div {
                class: "flex items-start gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    "Default"
                }
                Button {
                    size: ButtonSize::Icon,
                    variant: ButtonVariant::Outline,
                    "aria-label": "Submit",
                    ArrowUpRight { "aria-hidden": "true" }
                }
            }
            div {
                class: "flex items-start gap-2",
                Button {
                    size: ButtonSize::Lg,
                    variant: ButtonVariant::Outline,
                    "Large"
                }
                Button {
                    size: ButtonSize::IconLg,
                    variant: ButtonVariant::Outline,
                    "aria-label": "Submit",
                    ArrowUpRight { "aria-hidden": "true" }
                }
            }
        }
    }
}

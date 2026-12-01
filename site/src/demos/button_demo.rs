use dioxus::prelude::*;
use shadcn_dioxus::icons::ChevronRight;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonDemo() -> Element {
    let mut clicks = use_signal(|| 0u32);

    rsx! {
        div {
            class: "flex flex-col gap-4",
            div {
                class: "flex flex-wrap items-center gap-2",
                Button {
                    variant: ButtonVariant::Default,
                    on_press: move |_| clicks.set(clicks() + 1),
                    "Default ({clicks})"
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    "Secondary"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    "Outline"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    "Ghost"
                }
                Button {
                    variant: ButtonVariant::Destructive,
                    "Destructive"
                }
                Button {
                    variant: ButtonVariant::Link,
                    "Link"
                }
            }
            div {
                class: "flex flex-wrap items-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Xs,
                    "Extra Small"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    "Small"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Default,
                    "Default"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    "Large"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "Next",
                    ChevronRight {}
                }
            }
        }
    }
}

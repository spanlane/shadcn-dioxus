use dioxus::prelude::*;
use shadcn_dioxus::{AspectRatio, Button, ButtonSize, ButtonVariant};

#[component]
pub fn AspectRatioDemo() -> Element {
    let mut ratio = use_signal(|| 16.0_f64 / 9.0_f64);
    let mut label = use_signal(|| "16:9");

    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-3",
            div {
                class: "flex items-center gap-2",
                Button {
                    variant: if label() == "16:9" { ButtonVariant::Default } else { ButtonVariant::Outline },
                    size: ButtonSize::Xs,
                    on_press: move |_| {
                        ratio.set(16.0 / 9.0);
                        label.set("16:9");
                    },
                    "16:9"
                }
                Button {
                    variant: if label() == "4:3" { ButtonVariant::Default } else { ButtonVariant::Outline },
                    size: ButtonSize::Xs,
                    on_press: move |_| {
                        ratio.set(4.0 / 3.0);
                        label.set("4:3");
                    },
                    "4:3"
                }
                Button {
                    variant: if label() == "1:1" { ButtonVariant::Default } else { ButtonVariant::Outline },
                    size: ButtonSize::Xs,
                    on_press: move |_| {
                        ratio.set(1.0);
                        label.set("1:1");
                    },
                    "1:1"
                }
            }
            AspectRatio {
                ratio: ratio(),
                class: "overflow-hidden rounded-lg border bg-muted",
                div {
                    class: "flex h-full w-full items-center justify-center bg-gradient-to-br from-muted to-muted-foreground/15 text-sm font-medium text-muted-foreground",
                    "{label()} Preview Surface"
                }
            }
        }
    }
}

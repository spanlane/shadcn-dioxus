use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Progress};

#[component]
pub fn ProgressDemo() -> Element {
    let mut value = use_signal(|| 60.0_f64);
    let pct = value();

    rsx! {
        div {
            class: "flex w-full max-w-sm flex-col gap-4",
            div {
                class: "flex items-center justify-between text-sm",
                span { class: "font-medium", "Upload progress" }
                span { class: "text-muted-foreground", "{pct:.0}%" }
            }
            Progress {
                value: Some(value()),
                class: "w-full",
            }
            div {
                class: "flex items-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_press: move |_| value.set((value() - 15.0).clamp(0.0, 100.0)),
                    "-15%"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_press: move |_| value.set((value() + 15.0).clamp(0.0, 100.0)),
                    "+15%"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    on_press: move |_| value.set(60.0),
                    "Reset"
                }
            }
        }
    }
}

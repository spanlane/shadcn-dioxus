use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Meter};

#[component]
pub fn MeterDemo() -> Element {
    let mut value = use_signal(|| 64.0_f64);
    let current = value();

    rsx! {
        div {
            class: "flex w-full max-w-sm flex-col gap-4",
            div {
                class: "flex items-center justify-between text-sm",
                span { class: "font-medium", "Storage used" }
                span { class: "text-muted-foreground tabular-nums", "{current:.0}%" }
            }
            Meter {
                value: current,
                min: 0.0,
                max: 100.0,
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
                    on_press: move |_| value.set(64.0),
                    "Reset"
                }
            }
        }
    }
}

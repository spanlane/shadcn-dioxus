use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Field, FieldLabel, Progress};

#[component]
pub fn ProgressDemo() -> Element {
    let mut value = use_signal(|| 66.0_f64);
    let pct = value();

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4",
            Field {
                FieldLabel { r#for: "progress-demo-bar",
                    span { "Upload progress" }
                    span { class: "ms-auto tabular-nums", "{pct:.0}%" }
                }
                Progress {
                    id: "progress-demo-bar",
                    value: Some(pct),
                }
            }
            div { class: "flex items-center gap-2",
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
                    on_press: move |_| value.set(66.0),
                    "Reset"
                }
            }
        }
    }
}

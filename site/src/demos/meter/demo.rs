use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Meter, MeterIndicator};

#[component]
pub fn MeterDemo() -> Element {
    let mut value = use_signal(|| 62.0_f64);
    let current = value();
    let indicator_class = if current >= 85.0 {
        "bg-destructive"
    } else if current >= 65.0 {
        "bg-amber-500"
    } else {
        "bg-emerald-500"
    };
    let value_text = format!("{:.0}% used", current);

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-3",
            div { class: "flex items-center justify-between text-sm",
                span { id: "meter-storage-label", class: "font-medium", "Storage usage" }
                span { class: "tabular-nums text-muted-foreground", "{current:.0}%" }
            }
            Meter {
                min: 0.0,
                value: current,
                max: 100.0,
                "aria-labelledby": "meter-storage-label",
                "aria-valuetext": "{value_text}",
                MeterIndicator { class: indicator_class }
            }
            div { class: "flex items-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: move |_| value.set((value() - 15.0).clamp(0.0, 100.0)),
                    "-15%"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: move |_| value.set((value() + 15.0).clamp(0.0, 100.0)),
                    "+15%"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    on_click: move |_| value.set(62.0),
                    "Reset"
                }
            }
        }
    }
}

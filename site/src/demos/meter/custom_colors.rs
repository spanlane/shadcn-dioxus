use dioxus::prelude::*;
use shadcn_dioxus::{Meter, MeterIndicator};

#[component]
pub fn MeterCustomColors() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4",
            div { class: "flex flex-col gap-1.5",
                div { class: "flex items-center justify-between text-sm",
                    span { id: "meter-battery-label", class: "font-medium", "Battery" }
                    span { class: "tabular-nums text-muted-foreground", "82% (7h remaining)" }
                }
                Meter {
                    min: 0.0,
                    value: 82.0,
                    max: 100.0,
                    class: "h-3 bg-emerald-500/20",
                    "aria-labelledby": "meter-battery-label",
                    "aria-valuetext": "82% (7 hours remaining)",
                    MeterIndicator { class: "bg-emerald-500" }
                }
            }
            div { class: "flex flex-col gap-1.5",
                div { class: "flex items-center justify-between text-sm",
                    span { id: "meter-quota-label", class: "font-medium", "API quota" }
                    span { class: "tabular-nums text-muted-foreground", "4,200 / 5,000 req" }
                }
                Meter {
                    min: 0.0,
                    value: 4200.0,
                    max: 5000.0,
                    class: "h-3 bg-sky-500/20",
                    "aria-labelledby": "meter-quota-label",
                    "aria-valuetext": "4,200 of 5,000 requests used",
                    MeterIndicator { class: "bg-sky-500" }
                }
            }
        }
    }
}

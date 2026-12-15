use dioxus::prelude::*;
use shadcn_dioxus::Meter;

#[component]
pub fn MeterThresholds() -> Element {
    let readings = [
        (
            "cpu",
            "CPU load",
            28.0_f64,
            "28% (Optimal)",
            "bg-emerald-500",
        ),
        (
            "mem",
            "Memory usage",
            72.0_f64,
            "72% (Elevated)",
            "bg-amber-500",
        ),
        (
            "disk",
            "Disk capacity",
            94.0_f64,
            "94% (Critical)",
            "bg-destructive",
        ),
    ];

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4",
            for (id, label, val, text, bar_class) in readings {
                div { key: "{id}", class: "flex flex-col gap-1.5",
                    div { class: "flex items-center justify-between text-sm",
                        span { id: "meter-threshold-{id}", class: "font-medium", "{label}" }
                        span { class: "tabular-nums text-muted-foreground", "{text}" }
                    }
                    Meter::Root {
                        min: 0.0,
                        value: val,
                        max: 100.0,
                        "aria-labelledby": "meter-threshold-{id}",
                        "aria-valuetext": "{text}",
                        Meter::Indicator { class: bar_class }
                    }
                }
            }
        }
    }
}

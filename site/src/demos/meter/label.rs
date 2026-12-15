use dioxus::prelude::*;
use shadcn_dioxus::Meter;

#[component]
pub fn MeterLabel() -> Element {
    let used = 3000.0_f64;
    let max = 4000.0_f64;
    let value_label = format!("{used:.0} / {max:.0} tokens");

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-2",
            div { class: "flex items-center justify-between text-sm",
                span { id: "meter-tokens-label", class: "font-medium", "Tokens used" }
                span { class: "tabular-nums text-muted-foreground", "{value_label}" }
            }
            Meter::Root {
                min: 0.0,
                value: used,
                max: max,
                "aria-labelledby": "meter-tokens-label",
                "aria-valuetext": "{value_label}",
            }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{Label, Slider, SliderValue};

#[component]
pub fn SliderControlled() -> Element {
    let mut value = use_signal(|| SliderValue::Multiple(vec![0.3, 0.7]));
    let formatted = match value() {
        SliderValue::Single(v) => format!("{v:.1}"),
        SliderValue::Multiple(vals) => vals
            .iter()
            .map(|v| format!("{v:.1}"))
            .collect::<Vec<_>>()
            .join(", "),
    };

    rsx! {
        div {
            class: "mx-auto grid w-full max-w-xs gap-3",
            div {
                class: "flex items-center justify-between gap-2",
                Label { r#for: "slider-demo-temperature", "Temperature" }
                span {
                    class: "text-sm tabular-nums text-muted-foreground",
                    "{formatted}"
                }
            }
            Slider {
                id: "slider-demo-temperature",
                value: Some(value()),
                on_value_change: move |next: SliderValue| value.set(next),
                min: 0.0,
                max: 1.0,
                step: 0.1,
            }
        }
    }
}

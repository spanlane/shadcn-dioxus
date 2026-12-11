use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldTitle, Slider, SliderValue};

#[component]
pub fn FieldSlider() -> Element {
    let mut range = use_signal(|| (200.0_f64, 800.0_f64));
    let (low, high) = range();

    rsx! {
        Field {
            class: "w-full max-w-xs",
            FieldTitle { "Price Range" }
            FieldDescription {
                "Set your budget range ($"
                span { class: "font-medium tabular-nums", "{low as i64}" }
                " - "
                span { class: "font-medium tabular-nums", "{high as i64}" }
                ")."
            }
            Slider {
                value: Some(SliderValue::Multiple(vec![low, high])),
                on_value_change: move |next: SliderValue| {
                    if let SliderValue::Multiple(vals) = next {
                        if vals.len() >= 2 {
                            range.set((vals[0], vals[1]));
                        }
                    }
                },
                min: 0.0,
                max: 1000.0,
                step: 10.0,
                class: "mt-2 w-full",
                "aria-label": "Price Range",
            }
        }
    }
}

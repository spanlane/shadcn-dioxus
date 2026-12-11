use dioxus::prelude::*;
use shadcn_dioxus::{Slider, SliderValue};

#[component]
pub fn SliderMultiple() -> Element {
    rsx! {
        Slider {
            default_value: Some(SliderValue::Multiple(vec![10.0, 20.0, 70.0])),
            max: 100.0,
            step: 10.0,
            class: "mx-auto w-full max-w-xs",
        }
    }
}

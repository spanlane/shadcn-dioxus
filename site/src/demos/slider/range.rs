use dioxus::prelude::*;
use shadcn_dioxus::{Slider, SliderValue};

#[component]
pub fn SliderRange() -> Element {
    rsx! {
        Slider {
            default_value: Some(SliderValue::Multiple(vec![25.0, 50.0])),
            max: 100.0,
            step: 5.0,
            class: "mx-auto w-full max-w-xs",
        }
    }
}

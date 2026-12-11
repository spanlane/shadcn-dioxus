use dioxus::prelude::*;
use shadcn_dioxus::{Slider, SliderValue};

#[component]
pub fn SliderDemo() -> Element {
    rsx! {
        Slider {
            default_value: Some(SliderValue::Single(75.0)),
            max: 100.0,
            step: 1.0,
            class: "mx-auto w-full max-w-xs",
        }
    }
}

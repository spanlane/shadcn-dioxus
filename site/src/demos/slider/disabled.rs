use dioxus::prelude::*;
use shadcn_dioxus::{Slider, SliderValue};

#[component]
pub fn SliderDisabled() -> Element {
    rsx! {
        Slider {
            default_value: Some(SliderValue::Single(50.0)),
            max: 100.0,
            step: 1.0,
            disabled: true,
            class: "mx-auto w-full max-w-xs",
        }
    }
}

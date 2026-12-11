use dioxus::prelude::*;
use shadcn_dioxus::{Slider, SliderOrientation, SliderValue};

#[component]
pub fn SliderVertical() -> Element {
    rsx! {
        div {
            class: "mx-auto flex h-40 w-full max-w-xs items-center justify-center gap-6",
            Slider {
                default_value: Some(SliderValue::Single(50.0)),
                max: 100.0,
                step: 1.0,
                orientation: SliderOrientation::Vertical,
                class: "h-40!",
            }
            Slider {
                default_value: Some(SliderValue::Single(25.0)),
                max: 100.0,
                step: 1.0,
                orientation: SliderOrientation::Vertical,
                class: "h-40!",
            }
        }
    }
}

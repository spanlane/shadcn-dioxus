use dioxus::prelude::*;
use shadcn_dioxus::{Slider, SliderValue};

use crate::components::language_selector::{Language, use_current_language};

#[component]
pub fn SliderRtl() -> Element {
    let lang = use_current_language(Language::Ar);

    rsx! {
        Slider {
            default_value: Some(SliderValue::Single(75.0)),
            max: 100.0,
            step: 1.0,
            dir: Some(lang.dir()),
            class: "mx-auto w-full max-w-xs",
        }
    }
}

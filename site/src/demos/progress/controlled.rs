use dioxus::prelude::*;
use shadcn_dioxus::{Progress, Slider, SliderValue};

#[component]
pub fn ProgressControlled() -> Element {
    let mut value = use_signal(|| 50.0_f64);

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4",
            Progress { value: Some(value()) }
            Slider {
                value: Some(SliderValue::Single(value())),
                on_value_change: move |next: SliderValue| {
                    if let Some(first) = next.to_vec().first().copied() {
                        value.set(first);
                    }
                },
                min: 0.0,
                max: 100.0,
                step: 1.0,
            }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{Slider, SliderValue};

#[component]
pub fn SliderDemo() -> Element {
    let mut volume = use_signal(|| 50.0_f64);
    let mut range = use_signal(|| vec![25.0_f64, 75.0_f64]);

    let vol = volume();
    let range_values = range();
    let range_start = range_values.first().copied().unwrap_or(0.0);
    let range_end = range_values.get(1).copied().unwrap_or(100.0);

    rsx! {
        div {
            class: "flex w-full max-w-sm flex-col gap-6",
            div {
                class: "flex flex-col gap-2",
                div {
                    class: "flex items-center justify-between text-sm",
                    span { class: "font-medium", "Volume" }
                    span { class: "text-muted-foreground", "{vol:.0}%" }
                }
                Slider {
                    value: Some(SliderValue::Single(volume())),
                    on_value_change: move |next| {
                        if let SliderValue::Single(v) = next {
                            volume.set(v);
                        }
                    },
                    min: 0.0,
                    max: 100.0,
                    step: 1.0,
                }
            }
            div {
                class: "flex flex-col gap-2",
                div {
                    class: "flex items-center justify-between text-sm",
                    span { class: "font-medium", "Price Range" }
                    span { class: "text-muted-foreground", "${range_start:.0} – ${range_end:.0}" }
                }
                Slider {
                    value: Some(SliderValue::Multiple(range())),
                    on_value_change: move |next| {
                        if let SliderValue::Multiple(values) = next {
                            range.set(values);
                        }
                    },
                    min: 0.0,
                    max: 100.0,
                    step: 5.0,
                }
            }
        }
    }
}

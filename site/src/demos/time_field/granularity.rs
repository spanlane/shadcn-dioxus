use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarTime, TimeField, TimeFieldInput, TimeFieldLabel, TimeGranularity, TimeValue,
};

#[component]
pub fn TimeFieldGranularity() -> Element {
    let initial = CalendarTime::new(14, 35, 42, 0).map(TimeValue::Time);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            TimeField {
                default_value: initial,
                default_placeholder: initial,
                granularity: TimeGranularity::Hour,
                TimeFieldLabel { "Hour granularity" }
                TimeFieldInput {}
            }
            TimeField {
                default_value: initial,
                default_placeholder: initial,
                granularity: TimeGranularity::Minute,
                TimeFieldLabel { "Minute granularity (default)" }
                TimeFieldInput {}
            }
            TimeField {
                default_value: initial,
                default_placeholder: initial,
                granularity: TimeGranularity::Second,
                TimeFieldLabel { "Second granularity" }
                TimeFieldInput {}
            }
        }
    }
}

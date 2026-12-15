use dioxus::prelude::*;
use shadcn_dioxus::{CalendarTime, TimeField, TimeGranularity, TimeValue};

#[component]
pub fn TimeFieldGranularity() -> Element {
    let initial = CalendarTime::new(14, 35, 42, 0).map(TimeValue::Time);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            TimeField::Root {
                default_value: initial,
                default_placeholder: initial,
                granularity: TimeGranularity::Hour,
                TimeField::Label { "Hour granularity" }
                TimeField::Input {}
            }
            TimeField::Root {
                default_value: initial,
                default_placeholder: initial,
                granularity: TimeGranularity::Minute,
                TimeField::Label { "Minute granularity (default)" }
                TimeField::Input {}
            }
            TimeField::Root {
                default_value: initial,
                default_placeholder: initial,
                granularity: TimeGranularity::Second,
                TimeField::Label { "Second granularity" }
                TimeField::Input {}
            }
        }
    }
}

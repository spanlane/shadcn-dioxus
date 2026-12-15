use dioxus::prelude::*;
use shadcn_dioxus::{CalendarTime, HourCycle, TimeField, TimeValue};

#[component]
pub fn TimeFieldHourCycle() -> Element {
    let initial = CalendarTime::new(14, 30, 0, 0).map(TimeValue::Time);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            TimeField::Root {
                default_value: initial,
                default_placeholder: initial,
                hour_cycle: Some(HourCycle::H12),
                TimeField::Label { "12-hour clock" }
                TimeField::Input {}
            }
            TimeField::Root {
                default_value: initial,
                default_placeholder: initial,
                hour_cycle: Some(HourCycle::H24),
                TimeField::Label { "24-hour clock" }
                TimeField::Input {}
            }
        }
    }
}

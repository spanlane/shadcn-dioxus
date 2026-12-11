use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarTime, HourCycle, TimeField, TimeFieldInput, TimeFieldLabel, TimeValue,
};

#[component]
pub fn TimeFieldHourCycle() -> Element {
    let initial = CalendarTime::new(14, 30, 0, 0).map(TimeValue::Time);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            TimeField {
                default_value: initial,
                default_placeholder: initial,
                hour_cycle: Some(HourCycle::H12),
                TimeFieldLabel { "12-hour clock" }
                TimeFieldInput {}
            }
            TimeField {
                default_value: initial,
                default_placeholder: initial,
                hour_cycle: Some(HourCycle::H24),
                TimeFieldLabel { "24-hour clock" }
                TimeFieldInput {}
            }
        }
    }
}

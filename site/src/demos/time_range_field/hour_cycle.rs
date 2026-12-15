use dioxus::prelude::*;
use shadcn_dioxus::{CalendarTime, HourCycle, TimeRange, TimeRangeField, TimeValue};

#[component]
pub fn TimeRangeFieldHourCycle() -> Element {
    let start = CalendarTime::new(9, 30, 0, 0).map(TimeValue::Time);
    let end = CalendarTime::new(18, 0, 0, 0).map(TimeValue::Time);
    let initial = TimeRange::new(start, end);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            TimeRangeField::Root {
                default_value: Some(initial),
                default_placeholder: start,
                hour_cycle: Some(HourCycle::H12),
                TimeRangeField::Label { "12-hour clock" }
                div {
                    class: "flex items-center gap-2",
                    TimeRangeField::StartInput {}
                    span { class: "text-muted-foreground", "–" }
                    TimeRangeField::EndInput {}
                }
            }
            TimeRangeField::Root {
                default_value: Some(initial),
                default_placeholder: start,
                hour_cycle: Some(HourCycle::H24),
                TimeRangeField::Label { "24-hour clock" }
                div {
                    class: "flex items-center gap-2",
                    TimeRangeField::StartInput {}
                    span { class: "text-muted-foreground", "–" }
                    TimeRangeField::EndInput {}
                }
            }
        }
    }
}

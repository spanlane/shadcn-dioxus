use dioxus::prelude::*;
use shadcn_dioxus::{CalendarTime, TimeGranularity, TimeRange, TimeRangeField, TimeValue};

#[component]
pub fn TimeRangeFieldGranularity() -> Element {
    let start = CalendarTime::new(9, 15, 30, 0).map(TimeValue::Time);
    let end = CalendarTime::new(17, 45, 0, 0).map(TimeValue::Time);
    let initial = TimeRange::new(start, end);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            TimeRangeField::Root {
                default_value: Some(initial),
                default_placeholder: start,
                granularity: TimeGranularity::Hour,
                TimeRangeField::Label { "Hour granularity" }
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
                granularity: TimeGranularity::Minute,
                TimeRangeField::Label { "Minute granularity (default)" }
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
                granularity: TimeGranularity::Second,
                TimeRangeField::Label { "Second granularity" }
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

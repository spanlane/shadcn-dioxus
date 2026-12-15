use dioxus::prelude::*;
use shadcn_dioxus::{CalendarTime, TimeRange, TimeRangeField, TimeValue};

#[component]
pub fn TimeRangeFieldDemo() -> Element {
    let start = CalendarTime::new(9, 30, 0, 0).map(TimeValue::Time);
    let end = CalendarTime::new(17, 0, 0, 0).map(TimeValue::Time);
    let initial = TimeRange::new(start, end);
    let mut range = use_signal(move || initial);

    let range_text = match (range().start, range().end) {
        (Some(s), Some(e)) => format!("{s} to {e}"),
        (Some(s), None) => format!("{s} to ..."),
        (None, Some(e)) => format!("... to {e}"),
        (None, None) => "None".to_string(),
    };

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            TimeRangeField::Root {
                default_value: Some(initial),
                default_placeholder: start,
                on_value_change: move |next: TimeRange| range.set(next),
                TimeRangeField::Label { "Office hours" }
                div {
                    class: "flex items-center gap-2",
                    TimeRangeField::StartInput {}
                    span { class: "text-muted-foreground", "–" }
                    TimeRangeField::EndInput {}
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Selected range: {range_text}"
            }
        }
    }
}

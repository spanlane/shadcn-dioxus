use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarTime, FieldInvalidEvent, FieldInvalidReason, TimeRange, TimeRangeField,
    TimeRangeFieldEndInput, TimeRangeFieldLabel, TimeRangeFieldStartInput, TimeValue,
};

#[component]
pub fn TimeRangeFieldMinMax() -> Element {
    let min_time = CalendarTime::new(8, 0, 0, 0).map(TimeValue::Time);
    let max_time = CalendarTime::new(18, 0, 0, 0).map(TimeValue::Time);
    let start = CalendarTime::new(15, 0, 0, 0).map(TimeValue::Time);
    let end = CalendarTime::new(11, 0, 0, 0).map(TimeValue::Time);
    let initial = TimeRange::new(start, end);
    let mut error_msg = use_signal(|| {
        Some("End time must be on or after the start time.".to_string())
    });

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            TimeRangeField {
                default_value: Some(initial),
                default_placeholder: start,
                min_value: min_time,
                max_value: max_time,
                validate: Callback::new(|range: TimeRange| {
                    if let (Some(s), Some(e)) = (range.start, range.end)
                        && e.time() < s.time()
                    {
                        return Some(vec![
                            "End time must be on or after the start time.".to_string(),
                        ]);
                    }
                    None
                }),
                on_value_change: move |next: TimeRange| {
                    if let (Some(s), Some(e)) = (next.start, next.end) {
                        let min_ok =
                            min_time.is_none_or(|m| s.time() >= m.time() && e.time() >= m.time());
                        let max_ok =
                            max_time.is_none_or(|m| s.time() <= m.time() && e.time() <= m.time());
                        if e.time() >= s.time() && min_ok && max_ok {
                            error_msg.set(None);
                        }
                    }
                },
                on_invalid: move |evt: FieldInvalidEvent| {
                    let msg = match evt.reason {
                        FieldInvalidReason::RangeOrder => {
                            "End time must be on or after the start time.".to_string()
                        }
                        FieldInvalidReason::Min => "Range cannot start before 8:00 AM.".to_string(),
                        FieldInvalidReason::Max => "Range cannot extend past 6:00 PM.".to_string(),
                        FieldInvalidReason::Unavailable => "Selected time is unavailable.".to_string(),
                        FieldInvalidReason::Custom(msgs) => msgs.join(" "),
                    };
                    error_msg.set(Some(msg));
                },
                TimeRangeFieldLabel { "Operating hours (8:00 AM – 6:00 PM)" }
                div {
                    class: "flex items-center gap-2",
                    TimeRangeFieldStartInput {}
                    span { class: "text-muted-foreground", "–" }
                    TimeRangeFieldEndInput {}
                }
            }
            if let Some(msg) = error_msg() {
                p {
                    class: "text-xs text-destructive",
                    "{msg}"
                }
            } else {
                p {
                    class: "text-xs text-muted-foreground",
                    "Valid time range."
                }
            }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarTime, FieldInvalidEvent, FieldInvalidReason, TimeField, TimeFieldInput,
    TimeFieldLabel, TimeValue,
};

#[component]
pub fn TimeFieldMinMax() -> Element {
    let min_time = CalendarTime::new(9, 0, 0, 0).map(TimeValue::Time);
    let max_time = CalendarTime::new(17, 0, 0, 0).map(TimeValue::Time);
    let initial = CalendarTime::new(11, 30, 0, 0).map(TimeValue::Time);
    let mut error_msg = use_signal(|| Option::<String>::None);

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            TimeField {
                default_value: initial,
                default_placeholder: initial,
                min_value: min_time,
                max_value: max_time,
                validate: Callback::new(|time: TimeValue| {
                    let t = time.time();
                    if t.hour == 12 && t.minute == 0 {
                        Some(vec!["12:00 PM is reserved for lunch.".to_string()])
                    } else {
                        None
                    }
                }),
                on_value_change: move |_| error_msg.set(None),
                on_invalid: move |evt: FieldInvalidEvent| {
                    let text = match evt.reason {
                        FieldInvalidReason::Min => "Time must be 9:00 AM or later.".to_string(),
                        FieldInvalidReason::Max => "Time must be 5:00 PM or earlier.".to_string(),
                        FieldInvalidReason::Unavailable => "Selected time is unavailable.".to_string(),
                        FieldInvalidReason::RangeOrder => "End time must follow start time.".to_string(),
                        FieldInvalidReason::Custom(msgs) => msgs.join(" "),
                    };
                    error_msg.set(Some(text));
                },
                TimeFieldLabel { "Support window (9:00 AM – 5:00 PM)" }
                TimeFieldInput {}
            }
            if let Some(msg) = error_msg() {
                p {
                    class: "text-xs text-destructive",
                    "{msg}"
                }
            } else {
                p {
                    class: "text-xs text-muted-foreground",
                    "Step before 9:00 AM, past 5:00 PM, or to 12:00 PM to trigger validation."
                }
            }
        }
    }
}

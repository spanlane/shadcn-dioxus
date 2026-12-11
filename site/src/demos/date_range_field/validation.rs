use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarDate, DateRangeField, DateRangeFieldEndInput, DateRangeFieldLabel,
    DateRangeFieldStartInput, DateValue, DateValueRange, FieldInvalidEvent, FieldInvalidReason,
};

#[component]
pub fn DateRangeFieldValidation() -> Element {
    let min_date = CalendarDate::new(2026, 4, 1).map(DateValue::Date);
    let max_date = CalendarDate::new(2026, 4, 30).map(DateValue::Date);
    let start = CalendarDate::new(2026, 4, 18).map(DateValue::Date);
    let end = CalendarDate::new(2026, 4, 12).map(DateValue::Date);
    let initial = DateValueRange::new(start, end);
    let mut error_msg = use_signal(|| {
        Some("End date must be on or after the start date.".to_string())
    });

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            DateRangeField {
                default_value: Some(initial),
                default_placeholder: start,
                min_value: min_date,
                max_value: max_date,
                on_value_change: move |next: DateValueRange| {
                    if let (Some(s), Some(e)) = (next.start, next.end) {
                        if e.date() >= s.date() {
                            error_msg.set(None);
                        }
                    }
                },
                on_invalid: move |evt: FieldInvalidEvent| {
                    let msg = match evt.reason {
                        FieldInvalidReason::RangeOrder => {
                            "End date must be on or after the start date.".to_string()
                        }
                        FieldInvalidReason::Min => "Range starts before April 1, 2026.".to_string(),
                        FieldInvalidReason::Max => "Range extends past April 30, 2026.".to_string(),
                        FieldInvalidReason::Unavailable => "Selected date is unavailable.".to_string(),
                        FieldInvalidReason::Custom(msgs) => msgs.join(" "),
                    };
                    error_msg.set(Some(msg));
                },
                DateRangeFieldLabel { "Reservation window (April 2026)" }
                div {
                    class: "flex items-center gap-2",
                    DateRangeFieldStartInput {}
                    span { class: "text-muted-foreground", "–" }
                    DateRangeFieldEndInput {}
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
                    "Valid date range."
                }
            }
        }
    }
}

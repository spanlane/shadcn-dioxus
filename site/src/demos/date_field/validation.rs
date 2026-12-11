use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarDate, DateField, DateFieldInput, DateFieldLabel, DateValue, FieldInvalidEvent,
    FieldInvalidReason,
};

#[component]
pub fn DateFieldValidation() -> Element {
    let min_date = CalendarDate::new(2026, 4, 10).map(DateValue::Date);
    let max_date = CalendarDate::new(2026, 4, 25).map(DateValue::Date);
    let initial = CalendarDate::new(2026, 4, 15).map(DateValue::Date);
    let mut error_msg = use_signal(|| Option::<String>::None);

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            DateField {
                default_value: initial,
                default_placeholder: initial,
                min_value: min_date,
                max_value: max_date,
                validate: Callback::new(|date: DateValue| {
                    if date.date().day == 13 {
                        Some(vec!["April 13 is unavailable for bookings.".to_string()])
                    } else {
                        None
                    }
                }),
                on_value_change: move |_| error_msg.set(None),
                on_invalid: move |evt: FieldInvalidEvent| {
                    let text = match evt.reason {
                        FieldInvalidReason::Min => "Date must be on or after 2026-04-10.".to_string(),
                        FieldInvalidReason::Max => "Date must be on or before 2026-04-25.".to_string(),
                        FieldInvalidReason::Unavailable => "Selected date is unavailable.".to_string(),
                        FieldInvalidReason::RangeOrder => "End date must follow start date.".to_string(),
                        FieldInvalidReason::Custom(msgs) => msgs.join(" "),
                    };
                    error_msg.set(Some(text));
                },
                DateFieldLabel { "Booking date (Apr 10 – Apr 25, excluding Apr 13)" }
                DateFieldInput {}
            }
            if let Some(msg) = error_msg() {
                p {
                    class: "text-xs text-destructive",
                    "{msg}"
                }
            } else {
                p {
                    class: "text-xs text-muted-foreground",
                    "Step the day segment to 09, 13, or 26 to trigger validation."
                }
            }
        }
    }
}

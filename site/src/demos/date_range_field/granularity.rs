use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarDate, CalendarDateTime, CalendarTime, DateRangeField, DateRangeFieldEndInput,
    DateRangeFieldLabel, DateRangeFieldStartInput, DateValue, DateValueRange, Granularity,
    HourCycle,
};

#[component]
pub fn DateRangeFieldGranularity() -> Element {
    let start = CalendarDate::new(2026, 4, 15)
        .zip(CalendarTime::from_hms(9, 0, 0))
        .map(|(d, t)| DateValue::DateTime(CalendarDateTime::new(d, t)));
    let end = CalendarDate::new(2026, 4, 15)
        .zip(CalendarTime::from_hms(17, 30, 0))
        .map(|(d, t)| DateValue::DateTime(CalendarDateTime::new(d, t)));
    let initial = DateValueRange::new(start, end);

    rsx! {
        DateRangeField {
            default_value: Some(initial),
            default_placeholder: start,
            granularity: Some(Granularity::Minute),
            hour_cycle: Some(HourCycle::H24),
            DateRangeFieldLabel { "Maintenance window (24h)" }
            div {
                class: "flex flex-wrap items-center gap-2",
                DateRangeFieldStartInput {}
                span { class: "text-muted-foreground", "–" }
                DateRangeFieldEndInput {}
            }
        }
    }
}

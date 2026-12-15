use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateRange, RangeCalendar};

#[component]
pub fn CalendarRange() -> Element {
    let start = CalendarDate::from_ymd_clamped(2026, 4, 12);
    let end = start.add_days(18);
    let mut range = use_signal(|| DateRange::new(Some(start), Some(end)));

    rsx! {
        RangeCalendar::Root {
            class: "rounded-lg border",
            default_placeholder: Some(start),
            today: Some(CalendarDate::from_ymd_clamped(2026, 4, 15)),
            value: Some(range()),
            on_value_change: move |next: DateRange| range.set(next),
            number_of_months: 2,
        }
    }
}

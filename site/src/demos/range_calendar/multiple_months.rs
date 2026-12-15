use dioxus::prelude::*;
use shadcn_dioxus::{CalendarCaptionLayout, CalendarDate, DateRange, RangeCalendar};

#[component]
pub fn RangeCalendarMultipleMonths() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 24),
            CalendarDate::new(2026, 5, 6),
        )
    });

    rsx! {
        RangeCalendar::Root {
            class: "rounded-lg border shadow-sm",
            today: Some(today),
            default_placeholder: Some(today),
            value: Some(range()),
            number_of_months: 2,
            paged_navigation: true,
            caption_layout: CalendarCaptionLayout::Dropdown,
            on_value_change: move |next: DateRange| range.set(next),
        }
    }
}

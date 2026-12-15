use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateRange, RangeCalendar, Weekday};

#[component]
pub fn RangeCalendarDisabledDates() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 13),
            CalendarDate::new(2026, 4, 17),
        )
    });

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            RangeCalendar::Root {
                class: "rounded-lg border shadow-sm",
                today: Some(today),
                default_placeholder: Some(today),
                value: Some(range()),
                min_value: CalendarDate::new(2026, 4, 1),
                max_value: CalendarDate::new(2026, 4, 30),
                exclude_disabled: true,
                is_date_disabled: Some(Callback::new(|date: CalendarDate| {
                    matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday)
                })),
                on_value_change: move |next: DateRange| range.set(next),
            }
            p { class: "text-xs text-muted-foreground",
                "Weekends are disabled and excluded from contiguous ranges."
            }
        }
    }
}

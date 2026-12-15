use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateRange, RangeCalendar};

#[component]
pub fn RangeCalendarMinMax() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 12),
            CalendarDate::new(2026, 4, 16),
        )
    });

    let range_text = match (range().start, range().end) {
        (Some(start), Some(end)) => format!("{start} to {end}"),
        (Some(start), None) => format!("{start} to ..."),
        (None, Some(end)) => format!("... to {end}"),
        (None, None) => "Select 3 to 10 days".to_string(),
    };

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            RangeCalendar::Root {
                class: "rounded-lg border shadow-sm",
                today: Some(today),
                default_placeholder: Some(today),
                value: Some(range()),
                min_days: Some(3),
                max_days: Some(10),
                on_value_change: move |next: DateRange| range.set(next),
            }
            p { class: "text-xs text-muted-foreground tabular-nums",
                "Range (3–10 days): {range_text}"
            }
        }
    }
}

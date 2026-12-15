use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateRange, RangeCalendar};

#[component]
pub fn RangeCalendarDemo() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 12),
            CalendarDate::new(2026, 4, 18),
        )
    });

    let range_text = match (range().start, range().end) {
        (Some(start), Some(end)) => format!("{start} to {end}"),
        (Some(start), None) => format!("{start} to ..."),
        (None, Some(end)) => format!("... to {end}"),
        (None, None) => "None".to_string(),
    };

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            RangeCalendar::Root {
                class: "rounded-lg border shadow-sm",
                today: Some(today),
                default_placeholder: Some(today),
                default_value: Some(DateRange::new(
                    CalendarDate::new(2026, 4, 12),
                    CalendarDate::new(2026, 4, 18),
                )),
                on_value_change: move |next: DateRange| range.set(next),
            }
            p { class: "text-xs text-muted-foreground tabular-nums",
                "Selected range: {range_text}"
            }
        }
    }
}

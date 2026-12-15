use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, CalendarDate, DateRange, RangeCalendar};

#[component]
pub fn RangeCalendarControlled() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 10),
            CalendarDate::new(2026, 4, 16),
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
            div { class: "flex flex-wrap items-center justify-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_press: move |_| {
                        range.set(DateRange::new(Some(today), Some(today.add_days(2))));
                    },
                    "3 days"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_press: move |_| {
                        range.set(DateRange::new(Some(today), Some(today.add_days(6))));
                    },
                    "7 days"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    on_press: move |_| range.set(DateRange::new(None, None)),
                    "Clear"
                }
            }
            RangeCalendar::Root {
                class: "rounded-lg border shadow-sm",
                today: Some(today),
                default_placeholder: Some(today),
                value: Some(range()),
                on_value_change: move |next: DateRange| range.set(next),
            }
            p { class: "text-xs text-muted-foreground tabular-nums",
                "Controlled range: {range_text}"
            }
        }
    }
}

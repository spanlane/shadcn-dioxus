use dioxus::prelude::*;
use shadcn_dioxus::{Calendar, CalendarDate, Card};

#[component]
pub fn CalendarBookedDates() -> Element {
    let initial = CalendarDate::from_ymd_clamped(2026, 4, 3);
    let mut selected = use_signal(|| Some(initial));

    rsx! {
        Card::Root { class: "mx-auto w-fit p-0",
            Card::Content { class: "p-0",
                Calendar::Root {
                    today: Some(CalendarDate::from_ymd_clamped(2026, 4, 15)),
                    default_placeholder: Some(initial),
                    value: Some(selected()),
                    on_value_change: move |next: Option<CalendarDate>| selected.set(next),
                    is_date_unavailable: Some(Callback::new(|date: CalendarDate| {
                        date.year == 2026 && date.month == 4 && (12..=22).contains(&date.day)
                    })),
                }
            }
        }
    }
}

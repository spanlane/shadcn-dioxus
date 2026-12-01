use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DatePicker, DateRange, DateRangePicker};

#[component]
pub fn DatePickerDemo() -> Element {
    let mut selected_date = use_signal(|| Option::<CalendarDate>::None);
    let mut selected_range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 15),
            CalendarDate::new(2026, 4, 20),
        )
    });

    let date_text = selected_date()
        .map(|date| date.to_string())
        .unwrap_or_else(|| "None".to_string());
    let range_text = match (selected_range().start, selected_range().end) {
        (Some(start), Some(end)) => format!("{start} to {end}"),
        (Some(start), None) => format!("{start} to ..."),
        (None, Some(end)) => format!("... to {end}"),
        (None, None) => "None".to_string(),
    };

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            div {
                class: "flex flex-col gap-1.5",
                DatePicker {
                    default_placeholder: CalendarDate::new(2026, 4, 15),
                    placeholder_text: "Pick a date",
                    on_value_change: move |next: Option<CalendarDate>| selected_date.set(next),
                }
                p {
                    class: "text-xs text-muted-foreground",
                    "Selected date: {date_text}"
                }
            }
            div {
                class: "flex flex-col gap-1.5",
                DateRangePicker {
                    default_placeholder: CalendarDate::new(2026, 4, 15),
                    default_value: Some(DateRange::new(
                        CalendarDate::new(2026, 4, 15),
                        CalendarDate::new(2026, 4, 20),
                    )),
                    on_value_change: move |next: DateRange| selected_range.set(next),
                }
                p {
                    class: "text-xs text-muted-foreground",
                    "Selected range: {range_text}"
                }
            }
        }
    }
}

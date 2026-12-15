use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DatePicker};

#[component]
pub fn DatePickerDemo() -> Element {
    let mut selected_date = use_signal(|| Option::<CalendarDate>::None);

    let date_text = selected_date()
        .map(|date| date.to_string())
        .unwrap_or_else(|| "None".to_string());

    rsx! {
        div {
            class: "flex flex-col items-start gap-2",
            DatePicker::Root {
                class: "w-[212px] justify-between font-normal",
                default_placeholder: CalendarDate::new(2026, 4, 15),
                value: Some(selected_date()),
                on_value_change: move |next: Option<CalendarDate>| selected_date.set(next),
                placeholder_text: "Pick a date",
            }
            p {
                class: "text-xs text-muted-foreground",
                "Selected date: {date_text}"
            }
        }
    }
}

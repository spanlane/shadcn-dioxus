use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateField, DateFieldInput, DateFieldLabel, DateValue};

#[component]
pub fn DateFieldDemo() -> Element {
    let initial = CalendarDate::new(2026, 4, 15).map(DateValue::Date);
    let mut selected = use_signal(move || initial);

    let selected_text = selected()
        .map(|date| date.to_string())
        .unwrap_or_else(|| "None".to_string());

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            DateField {
                default_value: initial,
                default_placeholder: initial,
                on_value_change: move |next: Option<DateValue>| selected.set(next),
                DateFieldLabel { "Appointment date" }
                DateFieldInput {}
            }
            p {
                class: "text-xs text-muted-foreground",
                "Selected date: {selected_text}"
            }
        }
    }
}

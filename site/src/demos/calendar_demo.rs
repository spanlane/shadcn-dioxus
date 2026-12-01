use dioxus::prelude::*;
use shadcn_dioxus::{Calendar, CalendarDate};

#[component]
pub fn CalendarDemo() -> Element {
    let mut selected = use_signal(|| CalendarDate::new(2026, 4, 15));
    let selected_text = selected()
        .map(|date| date.to_string())
        .unwrap_or_else(|| "None".to_string());

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            Calendar {
                class: "rounded-md border shadow-sm",
                default_placeholder: CalendarDate::new(2026, 4, 15),
                default_value: CalendarDate::new(2026, 4, 15),
                on_value_change: move |next: Option<CalendarDate>| selected.set(next),
            }
            p {
                class: "text-xs text-muted-foreground",
                "Selected date: {selected_text}"
            }
        }
    }
}

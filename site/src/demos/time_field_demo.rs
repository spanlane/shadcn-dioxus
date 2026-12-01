use dioxus::prelude::*;
use shadcn_dioxus::{CalendarTime, TimeField, TimeFieldInput, TimeFieldLabel, TimeValue};

#[component]
pub fn TimeFieldDemo() -> Element {
    let initial = CalendarTime::new(9, 30, 0, 0).map(TimeValue::Time);
    let mut selected = use_signal(move || initial);

    let selected_text = selected()
        .map(|time| time.to_string())
        .unwrap_or_else(|| "None".to_string());

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            TimeField {
                default_value: initial,
                default_placeholder: initial,
                on_value_change: move |next: Option<TimeValue>| selected.set(next),
                TimeFieldLabel { "Meeting time" }
                TimeFieldInput {}
            }
            p {
                class: "text-xs text-muted-foreground",
                "Selected time: {selected_text}"
            }
        }
    }
}

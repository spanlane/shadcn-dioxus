use dioxus::prelude::*;
use shadcn_dioxus::{Calendar, CalendarCaptionLayout, CalendarDate};

#[component]
pub fn CalendarDemo() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut selected = use_signal(|| Some(today));

    rsx! {
        Calendar::Root {
            class: "rounded-lg border",
            caption_layout: CalendarCaptionLayout::Dropdown,
            today: Some(today),
            default_placeholder: Some(today),
            value: Some(selected()),
            on_value_change: move |next: Option<CalendarDate>| selected.set(next),
        }
    }
}

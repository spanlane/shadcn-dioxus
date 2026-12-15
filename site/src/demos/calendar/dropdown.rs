use dioxus::prelude::*;
use shadcn_dioxus::{Calendar, CalendarCaptionLayout, CalendarDate};

#[component]
pub fn CalendarDropdown() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);

    rsx! {
        Calendar::Root {
            caption_layout: CalendarCaptionLayout::Dropdown,
            today: Some(today),
            default_placeholder: Some(today),
            class: "rounded-lg border",
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{Calendar, CalendarDate};

#[component]
pub fn CalendarBasic() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);

    rsx! {
        Calendar::Root {
            class: "rounded-lg border",
            today: Some(today),
            default_placeholder: Some(today),
        }
    }
}

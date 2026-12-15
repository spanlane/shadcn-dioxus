use dioxus::prelude::*;
use shadcn_dioxus::{CalendarCaptionLayout, CalendarDate, DatePicker, Field};

#[component]
pub fn DatePickerDob() -> Element {
    let mut date = use_signal(|| Option::<CalendarDate>::None);

    rsx! {
        Field::Root {
            class: "mx-auto w-44",
            Field::Label { r#for: "date-picker-dob", "Date of birth" }
            DatePicker::Root {
                id: "date-picker-dob",
                class: "w-full",
                default_placeholder: CalendarDate::new(1996, 6, 15),
                value: Some(date()),
                on_value_change: move |next| date.set(next),
                caption_layout: CalendarCaptionLayout::Dropdown,
                placeholder_text: "Select date",
            }
        }
    }
}

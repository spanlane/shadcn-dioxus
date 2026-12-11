use dioxus::prelude::*;
use shadcn_dioxus::{CalendarCaptionLayout, CalendarDate, DatePicker, Field, FieldLabel};

#[component]
pub fn DatePickerDob() -> Element {
    let mut date = use_signal(|| Option::<CalendarDate>::None);

    rsx! {
        Field {
            class: "mx-auto w-56",
            FieldLabel { r#for: "date-picker-dob", "Date of birth" }
            DatePicker {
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

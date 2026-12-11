use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DatePicker, Field, FieldLabel};

#[component]
pub fn DatePickerBasic() -> Element {
    let mut date = use_signal(|| Option::<CalendarDate>::None);

    rsx! {
        Field {
            class: "mx-auto w-56",
            FieldLabel { r#for: "date-picker-basic", "Date" }
            DatePicker {
                id: "date-picker-basic",
                class: "w-full",
                default_placeholder: CalendarDate::new(2026, 4, 15),
                value: Some(date()),
                on_value_change: move |next| date.set(next),
                placeholder_text: "Pick a date",
            }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DatePicker, DateRange, Field};

#[component]
pub fn DatePickerRange() -> Element {
    let mut range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 10),
            CalendarDate::new(2026, 4, 24),
        )
    });

    rsx! {
        Field::Root {
            class: "mx-auto w-60",
            Field::Label { r#for: "date-picker-range", "Date Picker Range" }
            DatePicker::Range {
                id: "date-picker-range",
                class: "w-full",
                default_placeholder: CalendarDate::new(2026, 4, 10),
                value: Some(range()),
                on_value_change: move |next| range.set(next),
                number_of_months: 2,
            }
        }
    }
}

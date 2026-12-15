use dioxus::prelude::*;
use shadcn_dioxus::{CalendarCaptionLayout, CalendarDate, DatePicker, Field, Input};

#[component]
pub fn DatePickerTime() -> Element {
    let mut date = use_signal(|| Option::<CalendarDate>::None);
    let mut time_value = use_signal(|| "10:30:00".to_string());

    rsx! {
        Field::Group {
            class: "mx-auto max-w-xs flex-row",
            Field::Root {
                Field::Label { r#for: "date-picker-optional", "Date" }
                DatePicker::Root {
                    id: "date-picker-optional",
                    class: "w-32 justify-between font-normal",
                    default_placeholder: CalendarDate::new(2026, 4, 15),
                    value: Some(date()),
                    on_value_change: move |next| date.set(next),
                    caption_layout: CalendarCaptionLayout::Dropdown,
                    placeholder_text: "Select date",
                }
            }
            Field::Root {
                class: "w-32",
                Field::Label { r#for: "time-picker-optional", "Time" }
                Input {
                    r#type: "time",
                    id: "time-picker-optional",
                    step: "1",
                    value: "{time_value}",
                    oninput: move |evt: FormEvent| time_value.set(evt.value()),
                    class: "appearance-none bg-background [&::-webkit-calendar-picker-indicator]:hidden [&::-webkit-calendar-picker-indicator]:appearance-none",
                }
            }
        }
    }
}

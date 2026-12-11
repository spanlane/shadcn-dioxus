use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarCaptionLayout, CalendarDate, DatePicker, Field, FieldGroup, FieldLabel, Input,
};

#[component]
pub fn DatePickerTime() -> Element {
    let mut date = use_signal(|| Option::<CalendarDate>::None);
    let mut time_value = use_signal(|| "10:30:00".to_string());

    rsx! {
        FieldGroup {
            class: "mx-auto max-w-sm flex-row gap-3",
            Field {
                class: "flex-1",
                FieldLabel { r#for: "date-picker-optional", "Date" }
                DatePicker {
                    id: "date-picker-optional",
                    class: "w-full",
                    default_placeholder: CalendarDate::new(2026, 4, 15),
                    value: Some(date()),
                    on_value_change: move |next| date.set(next),
                    caption_layout: CalendarCaptionLayout::Dropdown,
                    placeholder_text: "Select date",
                }
            }
            Field {
                class: "w-36",
                FieldLabel { r#for: "time-picker-optional", "Time" }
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

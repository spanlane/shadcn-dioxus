use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarDate, DateField, DateFieldInput, DateFieldLabel, DateValue, EditableSegmentKind,
};

#[component]
pub fn DateFieldDisabled() -> Element {
    let initial = CalendarDate::new(2026, 4, 15).map(DateValue::Date);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            DateField {
                default_value: initial,
                default_placeholder: initial,
                disabled: true,
                DateFieldLabel { "Disabled" }
                DateFieldInput {}
            }
            DateField {
                default_value: initial,
                default_placeholder: initial,
                read_only: true,
                DateFieldLabel { "Read-only" }
                DateFieldInput {}
            }
            DateField {
                default_value: initial,
                default_placeholder: initial,
                read_only_segments: vec![EditableSegmentKind::Year],
                DateFieldLabel { "Year locked (month & day editable)" }
                DateFieldInput {}
            }
        }
    }
}

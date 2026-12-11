use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarTime, EditableSegmentKind, TimeField, TimeFieldInput, TimeFieldLabel, TimeValue,
};

#[component]
pub fn TimeFieldDisabled() -> Element {
    let initial = CalendarTime::new(9, 30, 0, 0).map(TimeValue::Time);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            TimeField {
                default_value: initial,
                default_placeholder: initial,
                disabled: true,
                TimeFieldLabel { "Disabled" }
                TimeFieldInput {}
            }
            TimeField {
                default_value: initial,
                default_placeholder: initial,
                read_only: true,
                TimeFieldLabel { "Read-only" }
                TimeFieldInput {}
            }
            TimeField {
                default_value: initial,
                default_placeholder: initial,
                read_only_segments: vec![EditableSegmentKind::Hour],
                TimeFieldLabel { "Hour locked (minute & period editable)" }
                TimeFieldInput {}
            }
        }
    }
}

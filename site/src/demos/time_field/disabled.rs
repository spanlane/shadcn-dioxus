use dioxus::prelude::*;
use shadcn_dioxus::{CalendarTime, EditableSegmentKind, TimeField, TimeValue};

#[component]
pub fn TimeFieldDisabled() -> Element {
    let initial = CalendarTime::new(9, 30, 0, 0).map(TimeValue::Time);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            TimeField::Root {
                default_value: initial,
                default_placeholder: initial,
                disabled: true,
                TimeField::Label { "Disabled" }
                TimeField::Input {}
            }
            TimeField::Root {
                default_value: initial,
                default_placeholder: initial,
                read_only: true,
                TimeField::Label { "Read-only" }
                TimeField::Input {}
            }
            TimeField::Root {
                default_value: initial,
                default_placeholder: initial,
                read_only_segments: vec![EditableSegmentKind::Hour],
                TimeField::Label { "Hour locked (minute & period editable)" }
                TimeField::Input {}
            }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateField, DateValue, EditableSegmentKind};

#[component]
pub fn DateFieldDisabled() -> Element {
    let initial = CalendarDate::new(2026, 4, 15).map(DateValue::Date);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            DateField::Root {
                default_value: initial,
                default_placeholder: initial,
                disabled: true,
                DateField::Label { "Disabled" }
                DateField::Input {}
            }
            DateField::Root {
                default_value: initial,
                default_placeholder: initial,
                read_only: true,
                DateField::Label { "Read-only" }
                DateField::Input {}
            }
            DateField::Root {
                default_value: initial,
                default_placeholder: initial,
                read_only_segments: vec![EditableSegmentKind::Year],
                DateField::Label { "Year locked (month & day editable)" }
                DateField::Input {}
            }
        }
    }
}

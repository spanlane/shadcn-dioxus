use dioxus::prelude::*;
use shadcn_dioxus::{CalendarTime, EditableSegmentKind, TimeRange, TimeRangeField, TimeValue};

#[component]
pub fn TimeRangeFieldDisabled() -> Element {
    let start = CalendarTime::new(9, 0, 0, 0).map(TimeValue::Time);
    let end = CalendarTime::new(17, 0, 0, 0).map(TimeValue::Time);
    let initial = TimeRange::new(start, end);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            TimeRangeField::Root {
                default_value: Some(initial),
                default_placeholder: start,
                disabled: true,
                TimeRangeField::Label { "Disabled" }
                div {
                    class: "flex items-center gap-2",
                    TimeRangeField::StartInput {}
                    span { class: "text-muted-foreground", "–" }
                    TimeRangeField::EndInput {}
                }
            }
            TimeRangeField::Root {
                default_value: Some(initial),
                default_placeholder: start,
                read_only: true,
                TimeRangeField::Label { "Read-only" }
                div {
                    class: "flex items-center gap-2",
                    TimeRangeField::StartInput {}
                    span { class: "text-muted-foreground", "–" }
                    TimeRangeField::EndInput {}
                }
            }
            TimeRangeField::Root {
                default_value: Some(initial),
                default_placeholder: start,
                read_only_segments: vec![EditableSegmentKind::Minute],
                TimeRangeField::Label { "Minutes locked (hours & period editable)" }
                div {
                    class: "flex items-center gap-2",
                    TimeRangeField::StartInput {}
                    span { class: "text-muted-foreground", "–" }
                    TimeRangeField::EndInput {}
                }
            }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateRangeField, DateValue, DateValueRange};

#[component]
pub fn DateRangeFieldDisabled() -> Element {
    let start = CalendarDate::new(2026, 4, 15).map(DateValue::Date);
    let end = CalendarDate::new(2026, 4, 20).map(DateValue::Date);
    let initial = DateValueRange::new(start, end);

    rsx! {
        div {
            class: "flex flex-col items-start gap-4",
            DateRangeField::Root {
                default_value: Some(initial),
                default_placeholder: start,
                disabled: true,
                DateRangeField::Label { "Disabled" }
                div {
                    class: "flex items-center gap-2",
                    DateRangeField::StartInput {}
                    span { class: "text-muted-foreground", "–" }
                    DateRangeField::EndInput {}
                }
            }
            DateRangeField::Root {
                default_value: Some(initial),
                default_placeholder: start,
                read_only: true,
                DateRangeField::Label { "Read-only" }
                div {
                    class: "flex items-center gap-2",
                    DateRangeField::StartInput {}
                    span { class: "text-muted-foreground", "–" }
                    DateRangeField::EndInput {}
                }
            }
        }
    }
}

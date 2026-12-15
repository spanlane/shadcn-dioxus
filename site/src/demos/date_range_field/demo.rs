use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateRangeField, DateValue, DateValueRange};

#[component]
pub fn DateRangeFieldDemo() -> Element {
    let start = CalendarDate::new(2026, 4, 15).map(DateValue::Date);
    let end = CalendarDate::new(2026, 4, 20).map(DateValue::Date);
    let initial = DateValueRange::new(start, end);
    let mut range = use_signal(move || initial);

    let range_text = match (range().start, range().end) {
        (Some(s), Some(e)) => format!("{s} to {e}"),
        (Some(s), None) => format!("{s} to ..."),
        (None, Some(e)) => format!("... to {e}"),
        (None, None) => "None".to_string(),
    };

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            DateRangeField::Root {
                default_value: Some(initial),
                default_placeholder: start,
                on_value_change: move |next: DateValueRange| range.set(next),
                DateRangeField::Label { "Trip dates" }
                div {
                    class: "flex items-center gap-2",
                    DateRangeField::StartInput {}
                    span { class: "text-muted-foreground", "–" }
                    DateRangeField::EndInput {}
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Selected range: {range_text}"
            }
        }
    }
}

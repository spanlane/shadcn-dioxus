use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, CalendarTime, TimeRange, TimeRangeField,
    TimeRangeFieldEndInput, TimeRangeFieldLabel, TimeRangeFieldStartInput, TimeValue,
};

#[component]
pub fn TimeRangeFieldControlled() -> Element {
    let morning_start = CalendarTime::new(9, 0, 0, 0).map(TimeValue::Time);
    let morning_end = CalendarTime::new(12, 0, 0, 0).map(TimeValue::Time);
    let full_end = CalendarTime::new(17, 0, 0, 0).map(TimeValue::Time);

    let initial = TimeRange::new(morning_start, full_end);
    let mut range = use_signal(move || initial);

    let summary = match (range().start, range().end) {
        (Some(s), Some(e)) => format!("{s} → {e}"),
        (Some(s), None) => format!("{s} → ..."),
        (None, Some(e)) => format!("... → {e}"),
        (None, None) => "Empty".to_string(),
    };

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            TimeRangeField {
                value: Some(range()),
                default_placeholder: morning_start,
                on_value_change: move |next: TimeRange| range.set(next),
                TimeRangeFieldLabel { "Shift window" }
                div {
                    class: "flex items-center gap-2",
                    TimeRangeFieldStartInput {}
                    span { class: "text-muted-foreground", "–" }
                    TimeRangeFieldEndInput {}
                }
            }
            div {
                class: "flex flex-wrap items-center justify-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: move |_| range.set(TimeRange::new(morning_start, morning_end)),
                    "Morning (9–12)"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: move |_| range.set(TimeRange::new(morning_start, full_end)),
                    "Full day (9–17)"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    on_click: move |_| range.set(TimeRange::new(None, None)),
                    "Clear"
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Range: {summary}"
            }
        }
    }
}

use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, CalendarDate, DateRangeField, DateRangeFieldEndInput,
    DateRangeFieldLabel, DateRangeFieldStartInput, DateValue, DateValueRange,
};

#[component]
pub fn DateRangeFieldControlled() -> Element {
    let base_start = CalendarDate::new(2026, 4, 15).unwrap_or_default();
    let initial = DateValueRange::new(
        Some(DateValue::Date(base_start)),
        Some(DateValue::Date(base_start.add_days(3))),
    );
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
            DateRangeField {
                value: Some(range()),
                default_placeholder: Some(DateValue::Date(base_start)),
                on_value_change: move |next: DateValueRange| range.set(next),
                DateRangeFieldLabel { "Sprint window" }
                div {
                    class: "flex items-center gap-2",
                    DateRangeFieldStartInput {}
                    span { class: "text-muted-foreground", "–" }
                    DateRangeFieldEndInput {}
                }
            }
            div {
                class: "flex flex-wrap items-center justify-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: move |_| {
                        range.set(DateValueRange::new(
                            Some(DateValue::Date(base_start)),
                            Some(DateValue::Date(base_start.add_days(3))),
                        ));
                    },
                    "3 days"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: move |_| {
                        range.set(DateValueRange::new(
                            Some(DateValue::Date(base_start)),
                            Some(DateValue::Date(base_start.add_days(7))),
                        ));
                    },
                    "7 days"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    on_click: move |_| range.set(DateValueRange::new(None, None)),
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

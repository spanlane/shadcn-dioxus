use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, CalendarTime, TimeField, TimeFieldInput, TimeFieldLabel,
    TimeValue,
};

#[component]
pub fn TimeFieldControlled() -> Element {
    let initial = CalendarTime::new(9, 30, 0, 0).map(TimeValue::Time);
    let mut value = use_signal(move || initial);

    let formatted = value()
        .map(|t| t.to_string())
        .unwrap_or_else(|| "Empty".to_string());

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            TimeField {
                value: Some(value()),
                default_placeholder: initial,
                on_value_change: move |next: Option<TimeValue>| value.set(next),
                TimeFieldLabel { "Appointment time" }
                TimeFieldInput {}
            }
            div {
                class: "flex flex-wrap items-center justify-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: move |_| {
                        let base = value()
                            .map(|t| t.time())
                            .or_else(|| CalendarTime::new(9, 30, 0, 0))
                            .unwrap_or_default();
                        value.set(Some(TimeValue::Time(base.add_minutes(30))));
                    },
                    "+30 min"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: move |_| value.set(initial),
                    "Reset"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    on_click: move |_| value.set(None),
                    "Clear"
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Value: {formatted}"
            }
        }
    }
}

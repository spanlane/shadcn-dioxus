use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, CalendarDate, DateField, DateFieldInput, DateFieldLabel,
    DateValue,
};

#[component]
pub fn DateFieldControlled() -> Element {
    let initial = CalendarDate::new(2026, 4, 15).map(DateValue::Date);
    let mut value = use_signal(move || initial);

    let formatted = value()
        .map(|d| d.to_string())
        .unwrap_or_else(|| "Empty".to_string());

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            DateField {
                value: Some(value()),
                default_placeholder: initial,
                on_value_change: move |next: Option<DateValue>| value.set(next),
                DateFieldLabel { "Release date" }
                DateFieldInput {}
            }
            div {
                class: "flex items-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: move |_| {
                        let base = value()
                            .map(|d| d.date())
                            .or_else(|| CalendarDate::new(2026, 4, 15))
                            .unwrap_or_default();
                        value.set(Some(DateValue::Date(base.add_days(1))));
                    },
                    "+1 day"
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

use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, CalendarDate, CalendarDateTime, CalendarTime, DateField,
    DateFieldInput, DateFieldLabel, DateValue, Granularity, HourCycle,
};

#[component]
pub fn DateFieldGranularity() -> Element {
    let mut granularity = use_signal(|| Granularity::Minute);
    let mut hour_cycle = use_signal(|| HourCycle::H12);

    let initial = CalendarDate::new(2026, 4, 15)
        .zip(CalendarTime::from_hms(14, 30, 0))
        .map(|(d, t)| DateValue::DateTime(CalendarDateTime::new(d, t)));

    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            div {
                class: "flex flex-wrap items-center justify-center gap-2",
                for (label, g) in [
                    ("Day", Granularity::Day),
                    ("Hour", Granularity::Hour),
                    ("Minute", Granularity::Minute),
                    ("Second", Granularity::Second),
                ] {
                    Button {
                        key: "{label}",
                        variant: if granularity() == g {
                            ButtonVariant::Default
                        } else {
                            ButtonVariant::Outline
                        },
                        size: ButtonSize::Sm,
                        on_click: move |_| granularity.set(g),
                        "{label}"
                    }
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    size: ButtonSize::Sm,
                    on_click: move |_| {
                        hour_cycle.set(match hour_cycle() {
                            HourCycle::H12 => HourCycle::H24,
                            HourCycle::H24 => HourCycle::H12,
                        });
                    },
                    match hour_cycle() {
                        HourCycle::H12 => "12h",
                        HourCycle::H24 => "24h",
                    }
                }
            }
            DateField {
                default_value: initial,
                default_placeholder: initial,
                granularity: Some(granularity()),
                hour_cycle: Some(hour_cycle()),
                DateFieldLabel { "Scheduled timestamp" }
                DateFieldInput {}
            }
        }
    }
}

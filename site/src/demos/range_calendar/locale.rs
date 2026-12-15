use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, CalendarDate, CalendarLocale, DateRange, RangeCalendar,
};

#[component]
pub fn RangeCalendarLocale() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut locale = use_signal(|| CalendarLocale::EnUs);
    let mut range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 13),
            CalendarDate::new(2026, 4, 19),
        )
    });

    let active = locale();
    let presets = [
        ("en-US", CalendarLocale::EnUs),
        ("en-GB", CalendarLocale::EnGb),
        ("ko-KR", CalendarLocale::KoKr),
        ("ISO", CalendarLocale::Iso),
    ];

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            div { class: "flex flex-wrap items-center justify-center gap-2",
                for (label, target) in presets {
                    Button {
                        key: "{label}",
                        variant: if active == target {
                            ButtonVariant::Default
                        } else {
                            ButtonVariant::Outline
                        },
                        size: ButtonSize::Sm,
                        on_press: move |_| locale.set(target.clone()),
                        "{label}"
                    }
                }
            }
            RangeCalendar::Root {
                class: "rounded-lg border shadow-sm",
                today: Some(today),
                default_placeholder: Some(today),
                value: Some(range()),
                locale: Some(active.clone()),
                on_value_change: move |next: DateRange| range.set(next),
            }
        }
    }
}

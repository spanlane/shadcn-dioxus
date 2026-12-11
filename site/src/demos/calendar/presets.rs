use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Calendar, CalendarDate, Card, CardContent, CardFooter,
    CardSize,
};

const PRESETS: &[(&str, i64)] = &[
    ("Today", 0),
    ("Tomorrow", 1),
    ("In 3 days", 3),
    ("In a week", 7),
    ("In 2 weeks", 14),
];

#[component]
pub fn CalendarPresets() -> Element {
    let base_today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut selected = use_signal(|| Some(base_today));
    let mut current_month = use_signal(|| base_today.start_of_month());

    rsx! {
        Card {
            size: CardSize::Sm,
            has_footer: true,
            class: "mx-auto w-fit max-w-[300px]",
            CardContent {
                Calendar {
                    today: Some(base_today),
                    value: Some(selected()),
                    on_value_change: move |next: Option<CalendarDate>| selected.set(next),
                    placeholder: Some(current_month()),
                    on_placeholder_change: move |next: CalendarDate| current_month.set(next),
                    fixed_weeks: true,
                    class: "p-0 [--cell-size:--spacing(9.5)]",
                }
            }
            CardFooter { class: "flex flex-wrap gap-2 border-t",
                for (label, offset) in PRESETS {
                    Button {
                        key: "{offset}",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        class: "flex-1",
                        on_press: move |_| {
                            let next = base_today.add_days(*offset);
                            selected.set(Some(next));
                            current_month.set(next.start_of_month());
                        },
                        "{label}"
                    }
                }
            }
        }
    }
}

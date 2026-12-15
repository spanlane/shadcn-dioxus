use dioxus::prelude::*;
use dioxus_icons::lucide::Clock2;
use shadcn_dioxus::{
    Calendar, CalendarDate, Card, CardSize, Field, InputGroup, InputGroupAddonAlign,
};

#[component]
pub fn CalendarDateTimeDemo() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut selected = use_signal(|| Some(CalendarDate::from_ymd_clamped(2026, 4, 12)));

    rsx! {
        Card::Root {
            size: CardSize::Sm,
            has_footer: true,
            class: "mx-auto w-fit",
            Card::Content {
                Calendar::Root {
                    today: Some(today),
                    default_placeholder: Some(today),
                    value: Some(selected()),
                    on_value_change: move |next: Option<CalendarDate>| selected.set(next),
                    class: "p-0",
                }
            }
            Card::Footer { class: "border-t bg-card",
                Field::Group {
                    Field::Root {
                        Field::Label { r#for: "calendar-time-from", "Start Time" }
                        InputGroup::Root {
                            InputGroup::Input {
                                id: "calendar-time-from",
                                r#type: "time",
                                step: "1",
                                value: "10:30:00",
                                class: "appearance-none [&::-webkit-calendar-picker-indicator]:hidden [&::-webkit-calendar-picker-indicator]:appearance-none",
                            }
                            InputGroup::Addon { align: InputGroupAddonAlign::InlineStart,
                                Clock2 { class: "size-4 text-muted-foreground", "aria-hidden": "true" }
                            }
                        }
                    }
                    Field::Root {
                        Field::Label { r#for: "calendar-time-to", "End Time" }
                        InputGroup::Root {
                            InputGroup::Input {
                                id: "calendar-time-to",
                                r#type: "time",
                                step: "1",
                                value: "12:30:00",
                                class: "appearance-none [&::-webkit-calendar-picker-indicator]:hidden [&::-webkit-calendar-picker-indicator]:appearance-none",
                            }
                            InputGroup::Addon { align: InputGroupAddonAlign::InlineStart,
                                Clock2 { class: "size-4 text-muted-foreground", "aria-hidden": "true" }
                            }
                        }
                    }
                }
            }
        }
    }
}

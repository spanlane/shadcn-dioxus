use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use shadcn_dioxus::icons::Calendar as CalendarIcon;
use shadcn_dioxus::{
    ButtonVariant, Calendar, CalendarDate, CalendarLocale, Field, InputGroup, InputGroupAddonAlign,
    InputGroupButtonSize, Popover, PopoverAlign,
};

fn format_date(date: Option<CalendarDate>) -> String {
    date.map(|d| CalendarLocale::EnUs.long_date_label(d))
        .unwrap_or_default()
}

fn parse_flexible_date(raw: &str) -> Option<CalendarDate> {
    let trimmed = raw.trim();
    if let Some(iso) = CalendarDate::from_iso_str(trimmed) {
        return Some(iso);
    }
    let parts: Vec<&str> = trimmed.split('/').collect();
    if parts.len() == 3 {
        let month: u8 = parts[0].trim().parse().ok()?;
        let day: u8 = parts[1].trim().parse().ok()?;
        let year: i32 = parts[2].trim().parse().ok()?;
        return CalendarDate::new(year, month, day);
    }
    None
}

#[component]
pub fn DatePickerInput() -> Element {
    let initial = CalendarDate::new(2026, 6, 1);
    let mut open = use_signal(|| false);
    let mut date = use_signal(move || initial);
    let mut month = use_signal(move || initial);
    let mut input_value = use_signal(move || format_date(initial));

    rsx! {
        Field::Root {
            class: "mx-auto w-48",
            Field::Label { r#for: "date-picker-input", "Subscription Date" }
            InputGroup::Root {
                InputGroup::Input {
                    id: "date-picker-input",
                    value: "{input_value}",
                    placeholder: "2026-06-01",
                    oninput: move |evt: FormEvent| {
                        let raw = evt.value();
                        input_value.set(raw.clone());
                        if let Some(parsed) = parse_flexible_date(&raw) {
                            date.set(Some(parsed));
                            month.set(Some(parsed));
                        }
                    },
                    onkeydown: move |evt: KeyboardEvent| {
                        if evt.key() == Key::Named(NamedKey::ArrowDown) {
                            evt.prevent_default();
                            open.set(true);
                        }
                    },
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    has_button: true,
                    Popover::Root {
                        open: Some(open()),
                        on_open_change: move |next| open.set(next),
                        Popover::Trigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    InputGroup::Button {
                                        variant: ButtonVariant::Ghost,
                                        size: InputGroupButtonSize::IconXs,
                                        "aria-label": "Select date",
                                        attributes: attrs,
                                        CalendarIcon {}
                                        span { class: "sr-only", "Select date" }
                                    }
                                }
                            }),
                        }
                        Popover::Content {
                            class: "w-auto overflow-hidden p-0",
                            align: PopoverAlign::End,
                            align_offset: Some(-8.0),
                            side_offset: 10.0,
                            Calendar::Root {
                                value: Some(date()),
                                placeholder: month(),
                                default_placeholder: initial,
                                on_placeholder_change: move |next| month.set(Some(next)),
                                on_value_change: move |next: Option<CalendarDate>| {
                                    date.set(next);
                                    if next.is_some() {
                                        input_value.set(format_date(next));
                                        open.set(false);
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

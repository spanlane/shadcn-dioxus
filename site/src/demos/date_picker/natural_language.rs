use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use shadcn_dioxus::icons::Calendar as CalendarIcon;
use shadcn_dioxus::{
    ButtonVariant, Calendar, CalendarCaptionLayout, CalendarDate, CalendarLocale, Field,
    FieldLabel, InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton,
    InputGroupButtonSize, InputGroupInput, Popover, PopoverAlign, PopoverContent, PopoverTrigger,
};

const REFERENCE_DATE: (i32, u8, u8) = (2026, 4, 15);

fn reference_today() -> CalendarDate {
    CalendarDate::new(REFERENCE_DATE.0, REFERENCE_DATE.1, REFERENCE_DATE.2).unwrap_or_default()
}

fn parse_natural_date(raw: &str, base: CalendarDate) -> Option<CalendarDate> {
    let normalized = raw.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return None;
    }
    if let Some(iso) = CalendarDate::from_iso_str(&normalized) {
        return Some(iso);
    }
    match normalized.as_str() {
        "today" => Some(base),
        "tomorrow" => Some(base.add_days(1)),
        "yesterday" => Some(base.add_days(-1)),
        "next week" => Some(base.add_days(7)),
        "in a week" => Some(base.add_days(7)),
        "in 2 weeks" | "in two weeks" => Some(base.add_days(14)),
        _ => {
            if let Some(rest) = normalized.strip_prefix("in ") {
                let mut tokens = rest.split_whitespace();
                let count: i64 = tokens.next()?.parse().ok()?;
                let unit = tokens.next()?;
                match unit {
                    "day" | "days" => Some(base.add_days(count)),
                    "week" | "weeks" => Some(base.add_days(count * 7)),
                    _ => None,
                }
            } else {
                None
            }
        }
    }
}

fn format_long(date: Option<CalendarDate>) -> String {
    date.map(|d| CalendarLocale::EnUs.long_date_label(d))
        .unwrap_or_else(|| "Unscheduled".to_string())
}

#[component]
pub fn DatePickerNaturalLanguage() -> Element {
    let base = reference_today();
    let mut open = use_signal(|| false);
    let mut query = use_signal(|| "In 2 days".to_string());
    let mut date = use_signal(move || parse_natural_date("In 2 days", base));

    let published_label = format_long(date());

    rsx! {
        Field {
            class: "mx-auto max-w-xs",
            FieldLabel { r#for: "date-natural-input", "Schedule Date" }
            InputGroup {
                InputGroupInput {
                    id: "date-natural-input",
                    value: "{query}",
                    placeholder: "Tomorrow, next week, or in 5 days",
                    oninput: move |evt: FormEvent| {
                        let raw = evt.value();
                        query.set(raw.clone());
                        if let Some(parsed) = parse_natural_date(&raw, base) {
                            date.set(Some(parsed));
                        }
                    },
                    onkeydown: move |evt: KeyboardEvent| {
                        if evt.key() == Key::Named(NamedKey::ArrowDown) {
                            evt.prevent_default();
                            open.set(true);
                        }
                    },
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    has_button: true,
                    Popover {
                        open: Some(open()),
                        on_open_change: move |next| open.set(next),
                        PopoverTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    InputGroupButton {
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
                        PopoverContent {
                            class: "w-auto overflow-hidden p-0",
                            align: PopoverAlign::End,
                            side_offset: 8.0,
                            Calendar {
                                value: Some(date()),
                                default_placeholder: Some(base),
                                today: Some(base),
                                caption_layout: CalendarCaptionLayout::Dropdown,
                                on_value_change: move |next: Option<CalendarDate>| {
                                    date.set(next);
                                    if let Some(picked) = next {
                                        query.set(CalendarLocale::EnUs.long_date_label(picked));
                                        open.set(false);
                                    }
                                },
                            }
                        }
                    }
                }
            }
            p {
                class: "px-1 text-sm text-muted-foreground",
                "Your post will be published on "
                span { class: "font-medium text-foreground", "{published_label}" }
                "."
            }
        }
    }
}

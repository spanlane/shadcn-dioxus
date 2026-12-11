use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, CalendarDate, CalendarLocale, DateField, DateFieldInput,
    DateFieldLabel, DateValue,
};

#[component]
pub fn DateFieldLocale() -> Element {
    let mut locale_code = use_signal(|| "en-US");
    let initial = CalendarDate::new(2026, 4, 15).map(DateValue::Date);

    let locale = match locale_code() {
        "en-GB" => CalendarLocale::EnGb,
        "ko-KR" => CalendarLocale::KoKr,
        "iso" => CalendarLocale::Iso,
        _ => CalendarLocale::EnUs,
    };

    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            div {
                class: "flex flex-wrap items-center justify-center gap-2",
                for code in ["en-US", "en-GB", "ko-KR", "iso"] {
                    Button {
                        key: "{code}",
                        variant: if locale_code() == code {
                            ButtonVariant::Default
                        } else {
                            ButtonVariant::Outline
                        },
                        size: ButtonSize::Sm,
                        on_click: move |_| locale_code.set(code),
                        "{code}"
                    }
                }
            }
            DateField {
                default_value: initial,
                default_placeholder: initial,
                locale: Some(locale),
                DateFieldLabel { "Localized date" }
                DateFieldInput {}
            }
        }
    }
}

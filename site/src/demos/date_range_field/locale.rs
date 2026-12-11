use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, CalendarDate, CalendarLocale, DateRangeField,
    DateRangeFieldEndInput, DateRangeFieldLabel, DateRangeFieldStartInput, DateValue,
    DateValueRange,
};

#[component]
pub fn DateRangeFieldLocale() -> Element {
    let mut locale_code = use_signal(|| "en-US");
    let start = CalendarDate::new(2026, 4, 15).map(DateValue::Date);
    let end = CalendarDate::new(2026, 4, 22).map(DateValue::Date);
    let initial = DateValueRange::new(start, end);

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
            DateRangeField {
                default_value: Some(initial),
                default_placeholder: start,
                locale: Some(locale),
                DateRangeFieldLabel { "Localized range" }
                div {
                    class: "flex items-center gap-2",
                    DateRangeFieldStartInput {}
                    span { class: "text-muted-foreground", "–" }
                    DateRangeFieldEndInput {}
                }
            }
        }
    }
}

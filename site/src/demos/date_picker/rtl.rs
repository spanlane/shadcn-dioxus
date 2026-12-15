use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DatePicker};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct DatePickerCopy {
    placeholder: &'static str,
}

const TRANSLATIONS: Translations<DatePickerCopy> = Translations {
    en: DatePickerCopy {
        placeholder: "Pick a date",
    },
    ar: DatePickerCopy {
        placeholder: "اختر تاريخًا",
    },
    he: DatePickerCopy {
        placeholder: "בחר תאריך",
    },
};

#[component]
pub fn DatePickerRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let mut date = use_signal(|| Option::<CalendarDate>::None);

    rsx! {
        DatePicker::Root {
            class: "w-[212px] justify-between font-normal",
            default_placeholder: CalendarDate::new(2026, 4, 15),
            value: Some(date()),
            on_value_change: move |next| date.set(next),
            placeholder_text: t.placeholder,
            dir: Some(lang.dir()),
        }
    }
}

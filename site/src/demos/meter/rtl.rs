use dioxus::prelude::*;
use shadcn_dioxus::{Meter, MeterIndicator};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    label: &'static str,
    value_text: &'static str,
    display: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        label: "Storage capacity",
        value_text: "68% of storage used",
        display: "68%",
    },
    ar: Strings {
        label: "سعة التخزين",
        value_text: "تم استخدام ٦٨٪ من التخزين",
        display: "٦٨٪",
    },
    he: Strings {
        label: "קיבולת אחסון",
        value_text: "68% מהאחסון בשימוש",
        display: "68%",
    },
};

#[component]
pub fn MeterRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir_str();

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-2", "dir": dir,
            div { class: "flex items-center justify-between text-sm",
                span { id: "meter-rtl-label", class: "font-medium", "{t.label}" }
                span { class: "tabular-nums text-muted-foreground", "{t.display}" }
            }
            Meter {
                min: 0.0,
                value: 68.0,
                max: 100.0,
                "aria-labelledby": "meter-rtl-label",
                "aria-valuetext": "{t.value_text}",
                MeterIndicator {}
            }
        }
    }
}

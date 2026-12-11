use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLabel, Progress};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct ProgressCopy {
    label: &'static str,
}

const TRANSLATIONS: Translations<ProgressCopy> = Translations {
    en: ProgressCopy {
        label: "Upload progress",
    },
    ar: ProgressCopy {
        label: "تقدم الرفع",
    },
    he: ProgressCopy {
        label: "התקדמות העלאה",
    },
};

fn format_percent(lang: Language, num: u32) -> String {
    if lang == Language::Ar {
        const ARABIC_DIGITS: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];
        num.to_string()
            .chars()
            .map(|ch| {
                ch.to_digit(10)
                    .map(|d| ARABIC_DIGITS[d as usize])
                    .unwrap_or(ch)
            })
            .collect()
    } else {
        num.to_string()
    }
}

#[component]
pub fn ProgressRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let pct = format_percent(lang, 66);

    rsx! {
        Field { class: "w-full max-w-sm", "dir": lang.dir_str(),
            FieldLabel { r#for: "progress-upload-rtl",
                span { "{t.label}" }
                span { class: "ms-auto", "{pct}%" }
            }
            Progress {
                value: Some(66.0),
                id: "progress-upload-rtl",
                class: "rtl:rotate-180",
            }
        }
    }
}

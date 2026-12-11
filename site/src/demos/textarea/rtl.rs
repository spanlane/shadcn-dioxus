use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldLabel, Textarea};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    label: &'static str,
    placeholder: &'static str,
    description: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        label: "Feedback",
        placeholder: "Your feedback helps us improve...",
        description: "Share your thoughts about our service.",
    },
    ar: Strings {
        label: "التعليقات",
        placeholder: "تعليقاتك تساعدنا على التحسين...",
        description: "شاركنا أفكارك حول خدمتنا.",
    },
    he: Strings {
        label: "משוב",
        placeholder: "המשוב שלך עוזר לנו להשתפר...",
        description: "שתף את מחשבותיך על השירות שלנו.",
    },
};

#[component]
pub fn TextareaRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();

    rsx! {
        Field {
            class: "w-full max-w-xs",
            dir: dir_str,
            FieldLabel {
                r#for: "textarea-feedback-rtl",
                dir: dir_str,
                "{t.label}"
            }
            Textarea {
                id: "textarea-feedback-rtl",
                placeholder: t.placeholder,
                dir: dir_str,
                rows: Some(4),
            }
            FieldDescription {
                dir: dir_str,
                "{t.description}"
            }
        }
    }
}

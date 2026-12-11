use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldDescription, FieldLabel, Input};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    api_key: &'static str,
    placeholder: &'static str,
    description: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        api_key: "API Key",
        placeholder: "sk-...",
        description: "Your API key is encrypted and stored securely.",
    },
    ar: Strings {
        api_key: "مفتاح API",
        placeholder: "sk-...",
        description: "مفتاح API الخاص بك مشفر ومخزن بأمان.",
    },
    he: Strings {
        api_key: "מפתח API",
        placeholder: "sk-...",
        description: "מפתח ה-API שלך מוצפן ונשמר בצורה מאובטחת.",
    },
};

#[component]
pub fn InputRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();

    rsx! {
        Field {
            class: "w-full max-w-xs",
            dir: dir_str,
            FieldLabel { r#for: "input-rtl-api-key", "{t.api_key}" }
            Input {
                id: "input-rtl-api-key",
                r#type: "password",
                placeholder: t.placeholder,
                dir: dir_str,
            }
            FieldDescription { "{t.description}" }
        }
    }
}

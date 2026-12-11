use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, Label};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    label: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        label: "Accept terms and conditions",
    },
    ar: Strings {
        label: "قبول الشروط والأحكام",
    },
    he: Strings {
        label: "קבל תנאים והגבלות",
    },
};

#[component]
pub fn LabelRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir_str();

    rsx! {
        div { class: "flex items-center gap-2", "dir": dir,
            Checkbox { id: "terms-rtl", "dir": dir }
            Label { r#for: "terms-rtl", "dir": dir, "{t.label}" }
        }
    }
}

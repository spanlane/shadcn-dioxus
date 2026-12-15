use dioxus::prelude::*;
use shadcn_dioxus::Kbd;

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    hint: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        hint: "Keyboard shortcuts",
    },
    ar: Strings {
        hint: "اختصارات لوحة المفاتيح",
    },
    he: Strings {
        hint: "קיצורי מקלדת",
    },
};

#[component]
pub fn KbdRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();

    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            dir: dir_str,
            p {
                class: "text-sm text-muted-foreground",
                "{t.hint}"
            }
            Kbd::Group {
                Kbd::Root { "⌘" }
                Kbd::Root { "⇧" }
                Kbd::Root { "⌥" }
                Kbd::Root { "⌃" }
            }
            Kbd::Group {
                Kbd::Root { "Ctrl" }
                span { "+" }
                Kbd::Root { "B" }
            }
        }
    }
}

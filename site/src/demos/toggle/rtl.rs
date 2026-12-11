use dioxus::prelude::*;
use shadcn_dioxus::icons::Bookmark;
use shadcn_dioxus::{Toggle, ToggleSize, ToggleVariant};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    label: &'static str,
    aria_label: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        label: "Bookmark",
        aria_label: "Toggle bookmark",
    },
    ar: Strings {
        label: "إشارة مرجعية",
        aria_label: "تبديل الإشارة المرجعية",
    },
    he: Strings {
        label: "סימנייה",
        aria_label: "החלף סימנייה",
    },
};

#[component]
pub fn ToggleRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();

    rsx! {
        Toggle {
            variant: ToggleVariant::Outline,
            size: ToggleSize::Sm,
            dir: dir_str,
            "aria-label": t.aria_label,
            Bookmark { class: "group-data-[state=on]/toggle:fill-foreground" }
            "{t.label}"
        }
    }
}

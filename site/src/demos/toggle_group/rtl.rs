use dioxus::prelude::*;
use shadcn_dioxus::{ToggleGroup, ToggleGroupMode, ToggleVariant};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    list: &'static str,
    grid: &'static str,
    cards: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        list: "List",
        grid: "Grid",
        cards: "Cards",
    },
    ar: Strings {
        list: "قائمة",
        grid: "شبكة",
        cards: "بطاقات",
    },
    he: Strings {
        list: "רשימה",
        grid: "רשת",
        cards: "כרטיסים",
    },
};

#[component]
pub fn ToggleGroupRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);

    rsx! {
        ToggleGroup::Root {
            r#type: ToggleGroupMode::Single,
            variant: Some(ToggleVariant::Outline),
            default_value: "list",
            dir: Some(lang.dir()),
            ToggleGroup::Item {
                value: "list",
                "aria-label": t.list,
                "{t.list}"
            }
            ToggleGroup::Item {
                value: "grid",
                "aria-label": t.grid,
                "{t.grid}"
            }
            ToggleGroup::Item {
                value: "cards",
                "aria-label": t.cards,
                "{t.cards}"
            }
        }
    }
}
